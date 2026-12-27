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

**All of it has run on a console** with a real memory card. The card's errors were
pretended there (`pretend_card`): no run was made without a card, or with an unformatted
or full one.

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
any save: 700 to 760 ms on the card measured. An options screen can bear that; where a
player can be back in the game before the write comes, let it be written
[while the game goes on](#step-6-writing-while-the-game-goes-on):

```rust
.add_plugins(SettingsPlugin::<Settings>::new("settings").in_background())
```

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

The write (3 above) can also go on without stopping the game: `Autosave::default().in_background()`, see
[the next step](#step-6-writing-while-the-game-goes-on).

React to a failure once, not every time:

```rust
fn saved(mut done: MessageReader<Autosaved>) {
    for Autosaved(result) in done.read() {
        if let Err(error) = result { /* show `error` for a while; keep playing */ }
    }
}
```

## Step 6: writing while the game goes on

A memory card is slow. Measured on a PAL console with a real card, one autosave of 63
bytes in `examples/gleamway`:

| What the card does | Time |
|---|---|
| Says how it is, and its free room | 28 to 108 ms |
| Finds and reads `icon.sys` (once in a run) | 28 ms |
| Opens the save, emptying the old one | 275 ms |
| Writes 63 bytes | 207 to 250 ms |
| Closes it, writing what it held back | 185 ms |
| **In all** | **850 ms** |

The first save of all, which makes the folder and its icon too, took 2.1 seconds. With
`store` the game stands still for that. The console's main processor has nothing to do
meanwhile, though: the work is the I/O processor's. So the engine can hand over one call
at a time and draw frames until its answer is there.

For the autosave it is one word:

```rust
app.insert_resource(Autosave::new(2, 50, 250).in_background());   // examples/gleamway
```

Everything of [step 5](#step-5-an-autosave-with-its-notice) stays as it is; the notice is
up for as long as the card is busy, and `hold_frames` more.

For saves of your own, add the plugin and ask for the background:

```rust
app.add_plugins(BackgroundSavesPlugin);

fn save(mut saves: ResMut<Saves>, progress: Res<Progress>) {
    // Comes back at once; the card is written over the next frames.
    let _ = saves.store_in_background("progress", progress.to_bytes());
}

fn saved(mut written: MessageReader<SaveWritten>) {
    for SaveWritten { name, result } in written.read() {
        if let Err(error) = result { println!("{name}: {error}"); }
    }
}
```

`examples/saves` writes 20,000 bytes that way: the card took 79 frames (1.6 seconds) for
them, and the work of the longest frame meanwhile was 2.9 ms.

- **The files are the same, in the same order**: the card is looked at, then come the
  folder and its icon files if they are missing, and the save last. `store` uses the
  same code and waits for it.
- **The errors are the same**; they come in the message (or `Autosaved`) instead of being
  given back. Only `BadName` comes at once.
- **Several saves wait for each other.** One that has not begun is replaced by a newer
  one of the same name.
- **`load` gives what is on its way** until it is on the card. Reading *another* save
  waits for the one call the card is busy with, which can be a quarter of a second: read
  before you save, or after.
- **`store` and `delete` wait for everything in the background first**, and the game
  stands still meanwhile. So does a settings write without `.in_background()`.
- **Show a notice until the message has come** (`saves.writing()`): the game looks as if
  nothing were going on, and the card must stay in all the same.
- Ending the program (`ps2_rt::platform::exit`, a panic too) waits for the file being
  written to be whole. A reset from outside does not wait: it is like switching off. Saves behind it in the line are lost: ask `writing()` first, or `finish()`.

Change `.in_background()` in `examples/gleamway/src/lib.rs` to nothing and walk to the
pond: on a console the picture stands still as the notice comes up.

## Step 7: when the power goes off

A save is replaced by emptying the old file and writing the new one, with `store` and in
the background alike. That takes the card most of a second. If the console is switched
off in it, the old save is gone and the new one is not whole: `load_data` says `Damaged`,
and the player has lost everything.

One word keeps the old one until the new one is whole:

```rust
app.insert_resource(Saves::new("SLUS_990.21", "My Game").in_two_copies());
```

Nothing else changes: `store`, `load`, the slots, `Autosave` and `SettingsPlugin` are used
as before. What happens on the card, for a save named `progress`:

1. It has two files, `progress` and `progress.2`. Each is a whole save, behind a number
   and a checksum.
2. A write reads both and finds the newest whole one: right checksum, highest number.
3. It writes to the *other* file, with the next number. The newest whole one is not
   touched.
4. If the write is cut short, that file's checksum is wrong, so it does not count. `load`
   takes the newest whole copy: the save before.
5. The next write goes to the broken file again, and mends it.

`examples/slots` cuts a write short and goes on:

```rust
let newest = saves.load("twice")?;                          // the file as it is on the card
let _ = saves.store("twice", &newest[..newest.len() / 2]);  // half of it, as a cut leaves it

twice.load_data::<Progress>("twice")   // the save before: Ok(level 2), not Damaged
```

Take `.in_two_copies()` out of that example and the check "a write cut short leaves the
save before it" fails: the save is `Damaged`.

- **Saves from before load as they did.** A plain file `progress`, written by a version of
  your game without this, counts as older than any copy. The first write leaves it alone
  and makes `progress.2`; only when that is whole is the plain one replaced.
- **Keep it once you have shipped it.** A version without `.in_two_copies()` takes the
  first file for a plain save, and `load_data` says `Damaged`.
- **It costs** twice the room (at least 1 KB more a save), 22 bytes a copy, and two short
  reads for every `load` and every write. Names may have 29 letters instead of 31.
- `Damaged` can still come: when the very first write of a save is cut short, there is
  nothing before it.
- It protects the save's own two files. That a card survives being pulled out while its
  driver updates the card's table of files is the driver's work, and has not been tried
  here: the notice stays necessary.

A unit test cuts the power at every step of a write and after every byte
(`crates/bevy_ps2/src/save_job.rs`), from a plain save, one copy and two: the old save or
the whole new one always loads. **It has not been run on a console yet.**

## What each platform does

| | PS2 | PC | Web |
|---|---|---|---|
| A save | A file in `mc0:/BA<ID>/` | A file in `saves/BA<ID>/` | An item in the page's `localStorage` |
| Deleting | The file is removed | The file is removed | The item is removed |
| `list()` | The folder is read | The folder is read | The page tells the game what is stored when it loads |
| `free_space()` | The card's free clusters (libmc's `mcGetInfo`) | Always 8 MB | Always 8 MB |
| `NoCard`, `NotFormatted` | From the card's driver | Only when pretended | Only when pretended |
| `CardFull` | Checked before the write | Only when pretended | When the browser refuses the write (its storage for a site is a few megabytes) |
| In the background | Over many frames | Written before the end of the frame | Written before the end of the frame |
| A date | None | None | None |

On the web, deleting and listing work without any new function the page has to offer:
a page with an older `ps2.js` still loads a newer game. With such a page a deleted save
leaves an empty item behind (it reads as an empty file, not as a missing one), and
`list()` knows only what was written since the page was opened; slots do not depend on
`list()`. An empty file can be stored: the page tells "store nothing" (an empty file)
from "remove" by whether the game gives an address with it.

## Rules for a memory card

- **Writing is slow, and with `store` the game stands still meanwhile.** The smallest save
  takes 0.7 to 0.9 seconds, 20,000 bytes 1.6. The notice must be on screen in the frame *before* the call to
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

On a console with a real memory card, on a PC and on the web: `examples/saves` (12
checks), `examples/slots` (21; it has 24 now) and `examples/launches` (6).
Writing settings in the background and saves in two copies have not run on a console yet.

Not tried on a console: a missing, unformatted or really full card (only pretended), and
a card pulled out during a write.

Not done, and on the [roadmap](ROADMAP.md): how the save looks in the console's own
browser, a loader's virtual memory card, a date on a save, an icon of your own, and
the card in slot 2.
