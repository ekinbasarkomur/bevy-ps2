# Saves

```rust
app.insert_resource(Saves::new("SLUS_990.21", "Launch Counter"));

fn save(mut saves: ResMut<Saves>) {
    saves.store("progress", &[3, 1, 4]).unwrap();
    let back = saves.load("progress").unwrap();
}
```

A save is a name and some bytes. [`Saves`](reference.md#saves-1) is the one resource a
game inserts itself, because it needs to know which game it is.

| Platform | Where a save goes |
|---|---|
| PS2 | The memory card in slot 1, in the game's own folder (`mc0:/BASLUS-99021/` for the ID above), next to the two icon files the console's browser needs. With a loader's virtual memory card the same code writes to that |
| PC | `saves/<folder>/` in the folder the game runs in |
| Web | The browser's storage for the page (`localStorage`); it is there on the next visit, in the same browser |

`examples/saves` checks storing and loading; `examples/launches` is a small program
that uses them the way a game does; `examples/slots` has save slots, settings, damaged
saves, free space and an autosave.

**What has run on a console:** storing and loading a save by name (0.9.0). **Everything
else on this page is newer and has NOT been run on a console yet**: typed saves, slots,
deleting and listing, free space and the card's errors, settings, the autosave. It
passes on a PC and on the web and compiles for the console.

## The game ID and the title

`Saves::new(game_id, title)`:

- `game_id` is the disc's ID in the form `SLUS_990.21`. The folder on the card is named
  after it, which is how the console matches saves to games. Homebrew made with this
  project uses the range `SLUS_990.xx`; give each of your games its own number, and use
  the same ID when you build its [disc image](disc-images.md).
- `title` is what the console's browser shows: up to 32 letters, digits and spaces.

The first `store` creates the folder with `icon.sys` and `icon.icn`. The icon is a small
gem made by the engine; your own icon is not supported yet.

## Step 1: what is in a save

A save is a handful of numbers in a fixed order. Say which, once, by making your type
[`SaveData`](reference.md#savedata):

```rust
use bevy_ps2::{SaveData, SaveError, SaveReader, SaveWriter};

#[derive(Resource, Clone, PartialEq, Default)]
struct Progress { level: u32, health: f32, name: String }

impl SaveData for Progress {
    const TAG: [u8; 4] = *b"PRGS";   // four letters of your choice
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        save.u32(self.level).f32(self.health).str(&self.name);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress { level: save.u32()?, health: save.f32()?, name: save.str()?.into() })
    }
}
```

Then store and load the type itself:

```rust
saves.store_data("progress", &*progress)?;
let progress: Progress = saves.load_data("progress")?;
```

The engine puts 14 bytes in front of your fields: the tag, the version, the length and
a checksum (CRC-32) of everything. `load_data` checks them all. Whatever is wrong with
what is on the card (cut short by a console switched off during the write, changed,
another game's file, text that is not text) comes back as `SaveError::Damaged`. It is
never a panic and never a half-filled `Progress`.

The fields a save can hold: `u8`, `u16`, `u32`, `i32`, `f32`, `bool`, `str` (up to
65535 bytes) and `bytes`. Anything else is made of these: an enum is a `u8`, a `Vec3`
three `f32`s, a list a `u16` count and then each item.

There is no `serde` here. It was measured: `serde` with `postcard` added 7 KB to a web
build with two small types (2,844,219 to 2,851,371 bytes), so size is not the reason.
The reasons are that it brings three more crates and still no tag, version or checksum,
and that a format without field names cannot read an older save unless you keep the old
type around. If you want it for a large structure, put its bytes into one
`save.bytes(...)` field.

### When the save changes: versions

The day `Progress` gains a field, raise `VERSION` and read the field only from saves
that have it:

```rust
const VERSION: u16 = 2;

fn write(&self, save: &mut SaveWriter) {
    save.u32(self.level).f32(self.health).str(&self.name).u16(self.coins);
}

fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
    Ok(Progress {
        level: save.u32()?,
        health: save.f32()?,
        name: save.str()?.into(),
        // Version 1 had no coins.
        coins: if save.version() >= 2 { save.u16()? } else { 0 },
    })
}
```

A player's save from version 1 loads in version 2. A save from a version *newer* than
the game (`version() > VERSION`) is `Damaged`: the game cannot know what it means.
`examples/slots` checks both, and `examples/launches` shows the harder case, a save
from before the game had a tag and checksum at all.

Without a type, the same two halves are [`SaveWriter`](reference.md#savewriter) and
[`SaveReader`](reference.md#savereader):

```rust
let mut save = SaveWriter::new(*b"PRGS", 1);
save.u32(3).f32(0.5);
saves.store("progress", &save.finish())?;

let bytes = saves.load("progress")?;
let mut save = SaveReader::new(&bytes, *b"PRGS")?;
let (level, health) = (save.u32()?, save.f32()?);
```

## Step 2: save slots

Three files to pick from, each with a line that says what is in it:

```rust
// Save into slot 0. The summary is yours to word; the stamp is a number that only
// grows (the seconds played), by which the newest slot is found.
saves.store_slot(0, "LEVEL 3  FOREST", seconds_played, &progress.to_bytes())?;

// The list for the load screen. Call it once when the screen opens.
for (number, slot) in saves.slots(3).iter().enumerate() {
    match slot {
        Slot::Empty => println!("SLOT {}  EMPTY", number + 1),
        Slot::Damaged => println!("SLOT {}  DAMAGED", number + 1),
        Slot::Used(info) => println!("SLOT {}  {}  {} MIN", number + 1, info.summary, info.stamp / 60),
    }
}

// Load, delete, continue:
let progress = Progress::from_bytes(&saves.load_slot(0)?)?;
saves.delete_slot(2)?;
if let Some(slot) = saves.newest_slot(3) { /* "CONTINUE" loads this one */ }
```

- Slots are numbered from 0 and are files named `slot-0`, `slot-1`, ... in the game's
  folder. There can be as many as fit; `slots(count)` looks at the first `count`.
- The summary is cut to 64 bytes. The stamp is yours: seconds played, or a count of
  saves. **There is no date.** The console has a clock, but this engine does not read
  it yet (PS2SDK reaches it through the disc drive's driver, which nothing here links
  or has tried), and a date that only a PC and a browser can give would make the
  slot list differ between platforms. Show the play time, as many console games do.
- `slots` reads every slot whole and checks it, which is what lets it say `Damaged`. On
  a memory card that is a moment per used slot: do it once per screen, not per frame.
- A damaged slot can be written over or deleted like any other.

`saves.list()` gives the names of all the game's saves, `saves.delete(name)` removes
one by name.

## Step 3: settings

Volumes, an inverted camera and vibration belong to the player, not to one slot: keep
them in a save of their own. Make the resource `SaveData` like any other save:

```rust
#[derive(Resource, Clone, Copy, PartialEq)]
struct Settings { master: u8, music: u8, effects: u8, voice: u8, invert_camera: bool, vibration: bool }

impl Default for Settings { /* what a new player gets */ }

impl SaveData for Settings {
    const TAG: [u8; 4] = *b"SETT";
    const VERSION: u16 = 1;
    fn write(&self, save: &mut SaveWriter) {
        save.u8(self.master).u8(self.music).u8(self.effects).u8(self.voice);
        save.bool(self.invert_camera).bool(self.vibration);
    }
    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Settings {
            master: save.u8()?, music: save.u8()?, effects: save.u8()?, voice: save.u8()?,
            invert_camera: save.bool()?, vibration: save.bool()?,
        })
    }
}
```

and add the plugin:

```rust
app.insert_resource(Saves::new("SLUS_990.21", "My Game"))
    .add_plugins(SettingsPlugin::<Settings>::new("settings"));
```

That is all. The plugin

1. inserts `Settings::default()`,
2. reads the save `settings` before `Startup` and replaces the defaults if it is there
   and whole (so every `Startup` system already sees the player's values),
3. stores it again when the resource has changed *and then stayed the same* for 25
   frames (`settle_frames`): a volume slider moved ten steps is one write.

Your options screen only changes `ResMut<Settings>`. The
[`SettingsFile<Settings>`](reference.md#settingsfile) resource says how it went:
`loaded` (`Some(Err(SaveError::NotFound))` on a first run), `stored`, and `pending()`,
which is true from a change until its write: show "SAVING" while it is.

The write is a few dozen bytes, but it is a write: the game stands still for it, as for
any save.

## Step 4: free space, and what can go wrong

`store` (and everything built on it) looks at the card *before* it writes, and returns
an error without touching the card if the save cannot go there:

| `SaveError` | When | What to tell the player |
|---|---|---|
| `NoCard` | No memory card in slot 1 | Insert one, or carry on without saving |
| `NotFormatted` | The card has never been formatted | Format it in the console's browser (this engine does not format cards) |
| `CardFull` | The save needs more room than is free | How much is needed; delete something in the browser |
| `Damaged` | What was read is not a whole save of that kind | Offer to start over or delete it |
| `NotFound` | No save by that name: the normal first run | Nothing |
| `BadName` | The name is not up to 31 letters, digits, `-` or `_` | (a mistake in the game) |

`format!("{error}")` gives each a short sentence in capitals (`NOT ENOUGH FREE SPACE ON
THE MEMORY CARD`), which the built-in font can show as it is.

To say before the player starts how much room the game wants:

```rust
match saves.free_space() {
    Ok(bytes) if bytes < 20 * 1024 => { /* "20 KB OF FREE SPACE ARE NEEDED" */ }
    Ok(_) => {}
    Err(error) => { /* NoCard or NotFormatted */ }
}
```

A card hands out room in pieces of 1024 bytes, so every save takes at least that, plus
about 5 KB once for the folder and its icon. A save that replaces one of the same name
gets the old one's room back first.

You cannot pull a card out of a PC. To see your game's messages anyway:

```rust
saves.pretend_card(Some(Err(SaveError::NoCard)));       // as if there were no card
saves.pretend_card(Some(Err(SaveError::NotFormatted)));
saves.pretend_card(Some(Ok(2048)));                     // a card with 2 KB left
saves.pretend_card(None);                               // the real one again
```

## Step 5: an autosave with its notice

A console game that saves by itself says so first, and asks that the memory card stay
in. [`Autosave`](reference.md#autosave) does the waiting:

```rust
app.add_plugins(AutosavePlugin);

// A line of text of your own. The engine fills in the words while they are due and
// empties it afterwards.
commands.spawn((
    SaveNotice::new("SAVING - DO NOT REMOVE THE MEMORY CARD"),
    Text::new("", 1, Color(255, 255, 255)),
    Transform::from_xyz(0.0, -200.0, 5.0),
));

// At a checkpoint:
fn checkpoint(mut autosave: ResMut<Autosave>, progress: Res<Progress>) {
    autosave.request("progress", progress.to_bytes());
    // or: autosave.request_slot(slot, "LEVEL 3", seconds, progress.to_bytes());
}
```

`request` only notes what to save. Then, by itself:

1. once 1500 frames (`interval_frames`; half a minute at 50 Hz) have passed since the
   last write, the notice comes on. The first request of a run does not wait: there
   has been no write yet;
2. it is drawn for 2 frames (`lead_frames`);
3. the save is written. The game stands still, with the notice on screen;
4. the notice stays for 50 more frames (`hold_frames`), so that it can be read even
   where a write takes no time;
5. an [`Autosaved`](reference.md#autosaved) message carries the result, and
   `autosave.last()` keeps it.

A request made while another waits replaces it, so asking often is harmless: the newest
data is what gets written, and never more often than the interval.
`Autosave::new(lead, hold, interval)` sets other timings.

If you draw the notice yourself (an icon, say), leave `SaveNotice` out and read
`autosave.showing()`.

React to a failure once, not every time:

```rust
fn saved(mut done: MessageReader<Autosaved>) {
    for Autosaved(result) in done.read() {
        if let Err(error) = result { /* show `error` for a while; keep playing */ }
    }
}
```

## What each platform does

| | PS2 | PC | Web |
|---|---|---|---|
| A save | A file in `mc0:/BA<ID>/` | A file in `saves/BA<ID>/` | An item in the page's `localStorage` |
| Deleting | The file is removed | The file is removed | The item is removed |
| `list()` | The folder is read | The folder is read | The page tells the game what is stored when it loads |
| `free_space()` | The card's free clusters (libmc's `mcGetInfo`) | Always 8 MB | Always 8 MB |
| `NoCard`, `NotFormatted` | From the card's driver | Only when pretended | Only when pretended |
| `CardFull` | Checked before the write | Only when pretended | When the browser refuses the write (its storage for a site is a few megabytes) |
| A date | None | None | None |

On the web, deleting and listing work without any new function the page has to offer:
a page with an older `ps2.js` still loads a newer game. With such a page a deleted save
leaves an empty item behind (it reads as an empty file, not as a missing one), and
`list()` knows only what was written since the page was opened; slots do not depend on
`list()`. An empty file can be stored: the page tells "store nothing" (an empty file)
from "remove" by whether the game gives an address with it.

## Rules for a memory card

- **Writing is slow and the game stands still meanwhile.** A card stores some tens of
  kilobytes a second. The notice must be on screen in the frame *before* the call to
  `store` ([`Autosave`](#step-5-an-autosave-with-its-notice) sees to that), and saves
  should be small.
- **Never switch the console off during a write**, and tell the player so.
- **A missing save is the normal first run**: `load` returns `SaveError::NotFound`.
- **No card is not a crash**: `store` returns `SaveError::NoCard`. Say so and carry on.
- **Treat what `load` returns as untrusted**: a card can hold a save from another
  version, a half-written one, or one somebody edited. `load_data` and `load_slot`
  check; with plain `load` the checking is yours.
- **Names** are up to 31 letters, digits, `-` or `_`; anything else is
  `SaveError::BadName`.
- Save at moments the player expects (the end of a level), not every few seconds.

## What is verified, and what is not

`examples/saves` (7 checks) passes on a console, a PC and the web: a save is written to
a real memory card and read back byte for byte. That run was before the work described
in steps 1 to 5.

**Not run on a console yet:** `examples/slots` (21 checks on a PC and the web) and the
new `examples/launches`. Three things in particular are written from PS2SDK's headers
and have never been linked or run: asking the card for its state and free room
(`mcGetInfo`), reading a folder (`fioDopen`, `fioDread`) and removing a file
(`unlink`). `store` now asks the card first, so `examples/saves` has to be run again
too.

Not done, and on the [roadmap](ROADMAP.md): how the save looks in the console's own
browser, a loader's virtual memory card, a date on a save, an icon of your own, the
card in slot 2, and writing without stopping the game.

## The features of this chapter, one by one

### Saves

#### What it is

A save is a name and some bytes. The same code writes it to the memory card on a console,
to a folder on a PC and to the browser's storage on the web. A type that is
[`SaveData`](reference.md#savedata) is stored with a tag, a version and a checksum, so
a broken or foreign save comes back as an error and never as half-filled data.

#### Turn it on

Insert the [`Saves`](reference.md#saves-1) resource. It is the one resource a game
inserts itself, because it needs the game's ID and title. A game without it saves nothing.

#### Smallest example

```rust
use bevy_ps2::Saves;

app.insert_resource(Saves::new("SLUS_990.21", "Launch Counter"));

fn save(mut saves: ResMut<Saves>) {
    saves.store("progress", &[3, 1, 4]).unwrap();
    let back = saves.load("progress").unwrap();
}
```

#### Settings and defaults

| Setting | What it is |
|---|---|
| `Saves::new(game_id, title)` | `game_id` is the disc's ID (`SLUS_990.21`), which names the save folder; `title` is what the console's browser shows, up to 32 letters, digits and spaces |
| `store(name, &bytes)`, `load(name)` | Write and read by name. Names are up to 31 letters, digits, `-` or `_` |
| `store_data(name, &value)`, `load_data::<T>(name)` | The same for a `SaveData` type: checked on the way back |
| `exists(name)`, `delete(name)`, `list()` | Whether it is there; remove it; the names of the game's saves |
| `free_space()` | Bytes free on the card; always 8 MB on a PC and the web |
| `pretend_card(state)` | Behave as if there were no card, or a full one, to try out messages on a PC |
| [`SaveWriter`](reference.md#savewriter), [`SaveReader`](reference.md#savereader) | The two halves by hand, without a type |

#### Blender properties

None: this is set in code.

#### Example program

- [`saves`](#the-saves-example): a save written and read back byte for byte.
- [`launches`](assets.md#the-launches-example): a typed save that still reads an older layout.
- [`slots`](#the-slots-example): damaged saves, free space and the card's errors.

#### Used in

Every example in which `SaveError`, `SaveData`, `SaveWriter` or `SaveReader` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `SaveError` at `examples/gleamway/src/lib.rs` line 143; `SaveData` at line 135; `SaveWriter` at line 139; `SaveReader` at line 143 |  |
| [`launches`](assets.md#the-launches-example) | `SaveError` at `examples/launches/src/lib.rs` line 63; `SaveData` at line 55; `SaveWriter` at line 59; `SaveReader` at line 63 |  |
| [`saves`](#the-saves-example) | `SaveError` at `examples/saves/src/lib.rs` line 48 |  |
| [`slots`](#the-slots-example) | `SaveError` at `examples/slots/src/lib.rs` line 69; `SaveData` at line 58; `SaveWriter` at line 62; `SaveReader` at line 69 |  |

#### Cost and limits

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

#### Guide and reference

- Guide: [Saves](#step-1-what-is-in-a-save),
  [what can go wrong](#step-4-free-space-and-what-can-go-wrong),
  [rules for a memory card](#rules-for-a-memory-card)
- Reference: [`Saves`](reference.md#saves-1), [`SaveError`](reference.md#saveerror),
  [`SaveData`](reference.md#savedata), [`SaveWriter`](reference.md#savewriter),
  [`SaveReader`](reference.md#savereader)
- Related features: [Save slots](#save-slots), [Settings that are kept](#settings-that-are-kept),
  [An autosave with its notice](#an-autosave-with-its-notice), [Disc images](disc-images.md#disc-images)

### Save slots

#### What it is

Numbered saves to pick from on a load screen. Each slot holds the game's bytes, a line
that says what is in it ("LEVEL 3  FOREST") and a number that only grows, by which the
newest slot is found for "continue". An empty slot and a damaged one are told apart.

#### Turn it on

Slots are methods of the [`Saves`](reference.md#saves-1) resource the game has
inserted: there is nothing else to add.

#### Smallest example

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

#### Settings and defaults

| Setting | What it is |
|---|---|
| `store_slot(slot, summary, stamp, &bytes)` | Writes a slot (numbered from 0). `stamp` is yours: seconds played, or a count of saves |
| `load_slot(slot)` | The bytes back; `NotFound` for an empty slot, `Damaged` for a broken one |
| `delete_slot(slot)` | Empties it |
| `slot(slot)`, `slots(count)` | A [`Slot`](reference.md#slot): `Empty`, `Used(SlotInfo)` or `Damaged` |
| `newest_slot(count)` | The slot with the highest stamp |
| [`SlotInfo`](reference.md#slotinfo) | `summary`, `stamp`, and `size` in bytes of the game's own data |
| [`SUMMARY_MAX`](reference.md#summary_max) | A summary is cut to 64 bytes |

#### Blender properties

None: this is set in code.

#### Example program

- [`slots`](#the-slots-example): three slots listed with their summaries, one deleted,
  damaged ones told apart.
- [`gleamway`](examples/gleamway.md): one save slot in a whole small game.

#### Used in

Every example in which `Slot`, `SlotInfo` or `SUMMARY_MAX` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Slot` at `examples/gleamway/src/demo.rs` line 515 |  |
| [`slots`](#the-slots-example) | `Slot` at `examples/slots/src/lib.rs` line 172 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. Reading a folder and
  removing a file on the card are written from PS2SDK's headers and have never been run.
- `slots` reads every slot whole and checks it. On a memory card that is a moment per
  used slot: do it once per screen, not per frame.
- There is no date: the engine does not read the console's clock yet. Show the play time.
- Slots are files named `slot-0`, `slot-1`, ... in the game's folder; there can be as
  many as fit on the card.

#### Guide and reference

- Guide: [Saves: Step 2: save slots](#step-2-save-slots)
- Reference: [`Saves`](reference.md#saves-1), [`Slot`](reference.md#slot),
  [`SlotInfo`](reference.md#slotinfo), [`SUMMARY_MAX`](reference.md#summary_max)
- Related features: [Saves](#saves-1), [An autosave with its notice](#an-autosave-with-its-notice),
  [Menus](ui.md#menus)

### Settings that are kept

#### What it is

Volumes, an inverted camera and vibration belong to the player, not to one save slot.
[`SettingsPlugin`](reference.md#settingsplugin) keeps a resource of yours in a save of
its own: it is read before the game starts and stored again a moment after it changes.
The options screen only changes the resource.

#### Turn it on

Make the resource [`SaveData`](reference.md#savedata) and `Default`, insert
[`Saves`](reference.md#saves-1), and add `SettingsPlugin::<T>::new(name)`. A game that
does not add the plugin runs none of it.

#### Smallest example

```rust
app.insert_resource(Saves::new("SLUS_990.21", "My Game"))
    .add_plugins(SettingsPlugin::<Settings>::new("settings"));

fn louder(mut settings: ResMut<Settings>) {
    settings.music = (settings.music + 10).min(100);   // stored half a second later
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `SettingsPlugin::<T>::new(name)` | | The name of the save the resource is kept in |
| `settle_frames` | 25 | Frames the resource must stay the same after a change before it is stored: a slider moved ten steps is one write |
| `SettingsFile<T>::loaded` | | How reading went at the start; `Some(Err(SaveError::NotFound))` on a first run |
| `SettingsFile<T>::stored` | | How the last write went |
| `SettingsFile<T>::pending()` | | True from a change until its write: show "SAVING" while it is |

#### Blender properties

None: this is set in code.

#### Example program

- [`slots`](#the-slots-example): settings in a save of their own, beside the slots.
- [`gleamway`](examples/gleamway.md): an options menu whose choices are kept.

#### Used in

Every example in which `SettingsPlugin`, `SettingsFile` or `SaveData` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `SettingsPlugin` at `examples/gleamway/src/lib.rs` line 319; `SettingsFile` at `examples/gleamway/src/demo.rs` line 338; `SaveData` at `examples/gleamway/src/lib.rs` line 135 |  |
| [`launches`](assets.md#the-launches-example) | `SaveData` at `examples/launches/src/lib.rs` line 55 |  |
| [`slots`](#the-slots-example) | `SettingsPlugin` at `examples/slots/src/lib.rs` line 179; `SettingsFile` at line 398; `SaveData` at line 58 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The plugin inserts `T::default()` and replaces it before `Startup` if the save is there
  and whole, so every `Startup` system already sees the player's values.
- The write is a few dozen bytes, but it is a write: the game stands still for it, as for
  any save.
- A choice of TV standard cannot change while the game runs: store it here and use it at
  the next start (see [Display options](display.md#display-options-pal-ntsc-and-169)).

#### Guide and reference

- Guide: [Saves: Step 3: settings](#step-3-settings)
- Reference: [`SettingsPlugin`](reference.md#settingsplugin),
  [`SettingsFile`](reference.md#settingsfile), [`SaveData`](reference.md#savedata)
- Related features: [Saves](#saves-1), [Menus](ui.md#menus),
  [Volume groups, fades and crossfades](audio.md#volume-groups-fades-and-crossfades)

### An autosave with its notice

#### What it is

A console game that saves by itself says so first, and asks that the memory card stay in.
[`Autosave`](reference.md#autosave) does the waiting: the game asks for a save at a
checkpoint, the notice comes on, the save is written, the notice stays long enough to be
read, and a message carries the result.

#### Turn it on

Add [`AutosavePlugin`](reference.md#autosaveplugin), beside a
[`Saves`](reference.md#saves-1) resource. A game that does not add it runs none of it.

#### Smallest example

```rust
app.add_plugins(AutosavePlugin);

// A line of text of your own; the engine fills in the words while they are due.
commands.spawn((
    SaveNotice::new("SAVING - DO NOT REMOVE THE MEMORY CARD"),
    Text::new("", 1, Color(255, 255, 255)),
    Transform::from_xyz(0.0, -200.0, 5.0),
));

fn checkpoint(mut autosave: ResMut<Autosave>, progress: Res<Progress>) {
    autosave.request("progress", progress.to_bytes());
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `lead_frames` | 2 | Frames the notice is drawn before the write |
| `hold_frames` | 50 | Frames it stays after the write |
| `interval_frames` | 1500 | The fewest frames between two writes (half a minute at 50 Hz) |
| `Autosave::new(lead, hold, interval)` | | With other timings |
| `request(name, bytes)`, `request_slot(slot, summary, stamp, bytes)` | | What to save when the next write is due |
| `showing()`, `pending()`, `last()`, `writes()` | | For a notice drawn by the game itself, and to see how it went |
| [`SaveNotice`](reference.md#savenotice) | | Component beside a `Text`: the words while the notice is due, empty otherwise |
| [`Autosaved`](reference.md#autosaved) | | Message with the result of each write |

#### Blender properties

None: this is set in code.

#### Example program

- [`slots`](#the-slots-example): an autosave with its notice, checked frame by frame.
- [`launches`](assets.md#the-launches-example): a start counter written by the autosave.
- [`gleamway`](examples/gleamway.md): an autosave into a slot in a whole small game.

#### Used in

Every example in which `AutosavePlugin`, `Autosave`, `Autosaved` or `SaveNotice` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `AutosavePlugin` at `examples/gleamway/src/lib.rs` line 314; `Autosave` at `examples/gleamway/src/demo.rs` line 339; `Autosaved` at line 343; `SaveNotice` at line 346 |  |
| [`launches`](assets.md#the-launches-example) | `AutosavePlugin` at `examples/launches/src/lib.rs` line 117; `Autosave` at line 118; `Autosaved` at line 174 |  |
| [`slots`](#the-slots-example) | `AutosavePlugin` at `examples/slots/src/lib.rs` line 185; `Autosave` at line 186; `Autosaved` at line 436; `SaveNotice` at line 232 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- The game stands still during the write, with the notice on screen. Writing without
  stopping the game is not done.
- A request made while another waits replaces it: the newest data is what gets written,
  and never more often than the interval. The first request of a run does not wait.
- React to a failure through `Autosaved` once, not every frame.

#### Guide and reference

- Guide: [Saves: Step 5: an autosave with its notice](#step-5-an-autosave-with-its-notice)
- Reference: [`AutosavePlugin`](reference.md#autosaveplugin),
  [`Autosave`](reference.md#autosave), [`Autosaved`](reference.md#autosaved),
  [`SaveNotice`](reference.md#savenotice)
- Related features: [Saves](#saves-1), [Save slots](#save-slots), [Text](2d/text.md#text)

## The examples of this chapter

### The `saves` example

#### What it shows

Saved games: it writes a save, reads it back, replaces it, and checks what a missing save
and a bad name report. On a console the save goes to the memory card in slot 1.

#### Picture

![The example saves on screen](images/examples/saves.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc saves --run` |
| In a browser | `./x web saves --run` |
| On a console | `./x ps2 saves --release --run` |
| Its checks | `./x pc saves --test`, `./x web saves --test`, `./x ps2 saves --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

7 checks (`./x pc saves --test`); the program prints each with `ok` or `FAIL`:

- a save is written
- it reads back byte for byte
- a second write replaces it
- the newer, shorter save is what loads
- the save exists
- a save that was never written is reported missing
- a name that is not a file name is refused

The program ends when they are done.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 32 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 22 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 37 |
| [Saves](#saves-1) | `SaveError` at `src/lib.rs` line 48 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 42 |
- **Engine types:** [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`FrameStats`](reference.md#framestats),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SaveError`](reference.md#saveerror),
  [`Saves`](reference.md#saves), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/saves/src/lib.rs`.

#### See also

- Guide: [Saves](saves.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `slots` example

#### What it shows

Everything a game does with saves beyond one named save: three slots listed with their
summaries, one deleted, damaged saves told apart, settings in a save of their own, free
space, the card's errors, and an autosave with its notice.

#### Picture

![The example slots on screen](images/examples/slots.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc slots --run` |
| In a browser | `./x web slots --run` |
| On a console | `./x ps2 slots --release --run` |
| Its checks | `./x pc slots --test`, `./x web slots --test`, `./x ps2 slots --release --test` |

#### Controls

None: it runs by itself: the whole run is a script.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 210 |
| [Volume groups, fades and crossfades](audio.md#volume-groups-fades-and-crossfades) | `Volumes` at `src/lib.rs` line 101 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 182 |
| [Saves](#saves-1) | `SaveError` at `src/lib.rs` line 69; `SaveData` at line 58; `SaveWriter` at line 62; `SaveReader` at line 69 |
| [Save slots](#save-slots) | `Slot` at `src/lib.rs` line 172 |
| [Settings that are kept](#settings-that-are-kept) | `SettingsPlugin` at `src/lib.rs` line 179; `SettingsFile` at line 398; `SaveData` at line 58 |
| [An autosave with its notice](#an-autosave-with-its-notice) | `AutosavePlugin` at `src/lib.rs` line 185; `Autosave` at line 186; `Autosaved` at line 436; `SaveNotice` at line 232 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 158 |
- **Engine types:** [`Autosave`](reference.md#autosave),
  [`AutosavePlugin`](reference.md#autosaveplugin),
  [`Autosaved`](reference.md#autosaved), [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Ps2Plugin`](reference.md#ps2plugin),
  [`SaveData`](reference.md#savedata), [`SaveError`](reference.md#saveerror),
  [`SaveNotice`](reference.md#savenotice), [`SaveReader`](reference.md#savereader),
  [`SaveWriter`](reference.md#savewriter), [`Saves`](reference.md#saves),
  [`SettingsFile`](reference.md#settingsfile),
  [`SettingsPlugin`](reference.md#settingsplugin), [`Slot`](reference.md#slot),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Not run on a console yet.

#### Files

`examples/slots/src/lib.rs`.

#### See also

- Guide: [Save slots](#step-2-save-slots)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
