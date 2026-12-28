# Saves

A save is what a game remembers after the console is switched off: the level reached,
the coins, the volume the player chose. This chapter is about writing that down and
reading it back. On a PlayStation 2 it goes to the memory card, on a PC to a folder, on
the web to the browser's storage, and the game's code is the same on all three.

![Three save slots with their summaries and play times, a line of settings, the free space, and the notice SAVING - DO NOT REMOVE THE MEMORY CARD](images/saves/notice.png)
*`examples/slots`, frame 36: three slots listed, the settings, the free space, and the
autosave's notice, still up three frames after slot 2 was written.*

```sh
./x pc slots --run       # or: ./x web slots --run, ./x ps2 slots --release --run
```

> **All of it has run on a real PlayStation 2** with a real memory card. The card's
> errors were pretended there (`pretend_card`): no run was made without a card, or with
> an unformatted or full one.

In this chapter:

- [A save by name](#a-save-by-name): the `Saves` resource, `store` and `load`, where a
  save goes, and what the memory card can answer.
- [The `saves` example](#the-saves-example), which does just that.
- [Typed saves and versions](#typed-saves-and-versions): a type of your own as a save,
  with a tag, a version and a checksum, so that a broken save is an error and not
  nonsense.
- [Save slots](saves/slots-settings-autosave.md#save-slots): numbered saves for a load screen, each with a line that
  says what is in it.
- [Settings that are kept](saves/slots-settings-autosave.md#settings-that-are-kept): the options screen's values in a
  save of their own, written by a plugin.
- [An autosave with its notice](saves/slots-settings-autosave.md#an-autosave-with-its-notice): saving at a checkpoint,
  with "do not remove the memory card" on screen first.
- [The `slots` example](saves/slots-settings-autosave.md#the-slots-example), which checks these
  and the two copies.
- [Writing while the game goes on](#writing-while-the-game-goes-on): a card takes the best
  part of a second for the smallest save; how to draw frames meanwhile.
- [When the power goes off](#when-the-power-goes-off): two copies of every save, so that a
  write cut short leaves the save before it.
- [What each platform does](#what-each-platform-does): a table to look things up in.

Two words used all through. A *resource* is one value the whole game shares, which a
system asks for with `Res<...>` or `ResMut<...>`; a *plugin* adds resources and systems
to the app in one line (see [Bevy in brief](bevy-in-brief.md)).

## A save by name

The smallest save is a name and some bytes. [`Saves`](reference.md#saves-1) is the
resource that writes and reads them. It is the one resource of the engine a game
inserts itself, because it has to be told which game it is.

From `examples/saves/src/lib.rs`:

```rust
fn main() {
    println!("saves");
    App::new()
        .add_plugins((Ps2Plugin, BackgroundSavesPlugin))
        .insert_resource(ClearColor(Color(20, 24, 48)))
        .insert_resource(Saves::new("SLUS_990.11", "Save Test"))
        .init_resource::<Background>()
        .add_systems(Startup, setup)
        .add_systems(First, (stand_still, in_background).chain())
        .add_systems(Update, slide)
        .add_systems(Last, written)
        .run();
}
```

`Saves::new(game_id, title)` takes two things:

- `game_id` is the disc's ID in the form `SLUS_990.11`. The folder on the card is named
  after it (`BASLUS-99011` here), which is how the console matches saves to games.
  Homebrew made with this project uses the range `SLUS_990.xx`; give each of your games
  its own number, and use the same ID when you build its [disc image](disc-images.md).
- `title` is what the console's browser shows under the save's icon: up to 32
  characters. Letters, digits, spaces and `- . : ! ?` are shown; anything else becomes
  a space.

Then any system can store and load:

From `examples/saves/src/lib.rs`, lines 110-126:

```rust
    let stored = saves.store("progress", &first);
    if stored == Err(SaveError::NoCard) {
        println!("no memory card to write to: nothing more can be checked");
    }
    t.check("a save is written", stored.is_ok());
    t.check(
        "it reads back byte for byte",
        saves.load("progress").as_deref() == Ok(&first[..]),
    );
    t.check(
        "a second write replaces it",
        saves.store("progress", &second).is_ok(),
    );
    t.check(
        "the newer, shorter save is what loads",
        saves.load("progress").as_deref() == Ok(&second[..]),
    );
```

- `store(name, &bytes)` writes the bytes under that name and replaces what was there.
  The first `store` of a run also makes the game's folder. On a console it puts two
  files beside the save that the console's browser needs to list it: `icon.sys` (the
  title) and `icon.icn` (the icon, a small gem the engine makes; an icon of your own is
  not supported yet).
- `load(name)` gives the bytes back as a `Vec<u8>`.
- Both return a `Result`. Nothing here panics: a game decides what to do when there is
  no memory card.

Where the save goes:

| Platform | Where |
|---|---|
| PlayStation 2 | The memory card in slot 1, in the game's own folder: `mc0:/BASLUS-99011/progress`. With a loader's virtual memory card the same code writes to that |
| PC | `saves/BASLUS-99011/progress` in the folder the game runs in. With `./x pc saves --run` that is `target/pc/debug/saves/` |
| Web | The browser's storage for the page (`localStorage`). It is there on the next visit, in the same browser |

### Free space, and what can go wrong

`store`, and everything built on it, looks at the card *before* it writes, and returns
an error without touching the card if the save cannot go there. These are all the
errors there are ([`SaveError`](reference.md#saveerror)):

| `SaveError` | When | What to tell the player |
|---|---|---|
| `NoCard` | No memory card in slot 1 | Insert one, or carry on without saving |
| `NotFormatted` | The card has never been formatted | Format it in the console's browser (this engine does not format cards) |
| `CardFull` | The save needs more room than is free | How much is needed; delete something in the browser |
| `Damaged` | What was read is not a whole save of that kind (see [typed saves](#typed-saves-and-versions)) | Offer to start over or delete it |
| `NotFound` | No save by that name: the normal first run | Nothing |
| `BadName` | The name is not 1 to 31 letters, digits, `-` or `_` | (a mistake in the game) |

`format!("{error}")` gives each a short sentence in capitals, such as `NOT ENOUGH FREE
SPACE ON THE MEMORY CARD`, which the built-in font can show as it is.

`saves.free_space()` says how many bytes are free, so that a game can say how much room
it wants before the player starts. `examples/slots` shows the number, or the error in
its place:

From `examples/slots/src/lib.rs`, lines 516-521:

```rust
            Line::Free if card_changed => {
                text.text = match saves.free_space() {
                    Ok(bytes) => format!("{} KB FREE", bytes / 1024),
                    Err(error) => format!("{error}"),
                };
            }
```

A card hands out room in pieces of 1024 bytes. `store` counts a save as its size
rounded up to whole pieces, plus one piece for its entry in the folder, plus five
pieces once for the folder and its icon. A save that replaces one of the same name gets
the old one's room back first. On a PC and on the web `free_space()` is always 8 MB.

You cannot pull a card out of a PC. `pretend_card` makes `store` and `free_space`
answer as if the card were in another state, so that you can see your game's messages
anyway:

From `examples/slots/src/lib.rs`, lines 410-426:

```rust
    // The card's states, pretended: each is refused before anything is written.
    let big = [7u8; 3000];
    saves.pretend_card(Some(Err(SaveError::NoCard)));
    let no_card = saves.store("big", &big);
    saves.pretend_card(Some(Err(SaveError::NotFormatted)));
    let unformatted = (saves.store("big", &big), saves.free_space());
    saves.pretend_card(Some(Ok(2048)));
    let full = saves.store("big", &big);
    saves.pretend_card(None);
    println!("no card: {no_card:?}; unformatted: {unformatted:?}; 2 KB left: {full:?}");
    t.check(
        "no card, an unformatted card and a full card each have their error",
        no_card == Err(SaveError::NoCard)
            && unformatted == (Err(SaveError::NotFormatted), Err(SaveError::NotFormatted))
            && full == Err(SaveError::CardFull)
            && !saves.exists("big"),
    );
```

`Some(Ok(2048))` is a card with 2 KB left; `None` is the real card again. The 3000
bytes need three pieces and one for the entry, 4096 bytes, so the card with 2048 free
is full for them.

What is pretended is the card's *answer*, not the files. A save that is really there
still loads while "no card" is pretended (`Saves::load` in
`crates/bevy_ps2/src/saves.rs` reads first and asks the card only when reading fails).
The first row of "Try changing" below shows it.

### Rules for a memory card

- **Writing is slow, and with `store` the game stands still meanwhile.** The smallest save
  takes 0.7 to 0.9 seconds, 20,000 bytes 1.6
  ([Writing while the game goes on](#writing-while-the-game-goes-on) is the way round
  that). Keep saves small, and have "saving" on screen in the frame
  *before* the call to `store`; [`Autosave`](saves/slots-settings-autosave.md#an-autosave-with-its-notice) sees to
  that.
- **Never switch the console off during a write**, and tell the player so.
- **A missing save is the normal first run**: `load` returns `SaveError::NotFound`.
- **No card is not a crash**: `store` returns `SaveError::NoCard`. Say so and carry on.
- **Treat what `load` returns as untrusted.** A card can hold a save from another
  version of the game, a half-written one, or one somebody edited. With plain `load`
  the checking is yours; [typed saves](#typed-saves-and-versions) do it for you.
- Save at moments the player expects (the end of a level), not every few seconds.

### Settings and defaults

There is nothing to set but the game's ID and title. The calls:

| Call | What it is |
|---|---|
| `Saves::new(game_id, title)` | The resource. `game_id` names the folder, `title` is shown by the console's browser |
| `store(name, &bytes)` | Writes, replacing a save of the same name. Looks at the card first |
| `load(name)` | The bytes back, or `NotFound` |
| `exists(name)` | Whether `load` would succeed. It reads the save to find out |
| `delete(name)` | Removes it; `NotFound` if there is none |
| `list()` | The names of the game's saves in alphabetical order, without the two icon files. Empty without a card |
| `free_space()` | Bytes free on the card; always 8 MB on a PC and the web |
| `pretend_card(state)` | Answers as if there were no card, an unformatted one or a nearly full one; `None` for the real one |

### Try changing

The rows that begin "In `saves`" are edits to `examples/saves/src/lib.rs` (12 checks),
the others to
`examples/slots/src/lib.rs` (24 checks). `./x pc saves --test` or `./x pc slots --test`
prints the checks; `git checkout examples/saves examples/slots` puts the files back.

| Change | What you see | What the checks report |
|---|---|---|
| In `saves`: put `saves.pretend_card(Some(Err(SaveError::NoCard)));` on a line of its own before `t.check("the save exists", ...)` | Nothing different on screen | 9 passed, 3 failed. "the save exists" still passes: the file is really there and loads. "a save that was never written is reported missing" fails: the answer is now `NoCard`, not `NotFound`. So do the two about the saves written later, in the background |
| In `saves`: the first `store("progress", &first)` becomes `store("my progress", &first)` | Nothing different on screen | 10 passed, 2 failed: "a save is written" (`BadName`: a space is not allowed) and "it reads back byte for byte" |
| In `saves`: `pattern(300, 7, 251)` becomes `pattern(300_000, 7, 251)`, a save of 300 KB | Nothing different on a PC, where a write takes no time. On a console the picture would stand still for the write: 20,000 bytes take 1.6 seconds | All 12 checks still pass |
| In `saves`: `"SLUS_990.11"` becomes `"SLUS_990.77"` | The save goes to a new folder, `BASLUS-99077`; the old one is not touched (`Saves::new` in `crates/bevy_ps2/src/saves.rs`) | All 12 pass; nothing in the checks names the folder |
| In `slots`: `saves.pretend_card(None);` becomes `saves.pretend_card(Some(Err(SaveError::NoCard)));`, so the card stays "missing" | The line of free space reads NO MEMORY CARD IN SLOT 1; the notice still comes and goes, but slot 2 stays EMPTY (the picture below) | 21 passed, 3 failed: "then they are stored, and read back the same" and both checks of autosave writes. The program prints `frame 33: autosave Err(NoCard)` |
| In `slots`: `let big = [7u8; 3000];` becomes `[7u8; 1000]` | Nothing different on screen | 23 passed, 1 failed: "no card, an unformatted card and a full card each have their error". 1000 bytes are one piece and one for the entry, 2048 bytes: they just fit the card with 2 KB left, so `big` is written |

![The slots example with NO MEMORY CARD IN SLOT 1 where the free space was](images/saves/no-card.png)
*`slots` at frame 36 with "no card" pretended from frame 3 on (the fifth row): the
free-space line shows the error's own sentence, slots 1 and 3 are still listed because
their files are really there, and slot 2, deleted earlier, stays empty because the
autosave could not write.*

### Common mistakes

- **`BadName` from `store`**: the name has a space, a dot or a slash in it, or more
  than 31 characters. A save's name is not a path: letters, digits, `-` and `_` only.
- **The picture freezes with nothing on screen to say why**: `store` was called in the
  same frame in which "SAVING" was spawned. Text is drawn at the end of a frame; the
  write has to come a frame later. `examples/saves` waits until frame 5 for this.
- **The game treats a first run as an error**: `NotFound` is what `load` answers when
  the player has never saved. Start a new game on it.
- **`load(...).unwrap()`**: a panic's message fills the TV the first time someone plays
  without a memory card. Match on the error.
- **Two games overwrite each other's saves**: they were given the same game ID.
- **A message never shows up on a PC**: a PC has no card to be missing. Use
  `pretend_card`.

### Used in

Every example in which `Saves` or `SaveError` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `Saves` at `examples/gleamway/src/demo.rs` line 337; `SaveError` at `examples/gleamway/src/lib.rs` line 143 | The game's one `Saves` resource; a CONTINUE that cannot load is refused with a sound, not a panic |
| [`launches`](assets/files.md#the-launches-example) | `Saves` at `examples/launches/src/lib.rs` line 114; `SaveError` at line 63 | Reads its count with `load` on frame 3 and takes `NotFound` for a first start |
| [`saves`](#the-saves-example) | `Saves` at `examples/saves/src/lib.rs` line 60; `SaveError` at line 41 | Stores, loads and replaces one save by name; checks `NotFound` and `BadName` |
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | `Saves` at `examples/slots/src/lib.rs` line 185; `SaveError` at line 70 | Free space, `delete`, `list`, and the card's three pretended states |

### What it costs

- Console status: **run on a real PlayStation 2** with a real memory card: `saves` (12
  checks), [`slots`](saves/slots-settings-autosave.md#the-slots-example) (24) and
  [`launches`](assets/files.md#the-launches-example) (6). Not tried there: a missing,
  unformatted or really full card (only pretended), and a card pulled out during a write
  ([`console-todo/saves2.md`](../console-todo/saves2.md)).
- Writing is slow: 0.7 to 0.9 seconds for the smallest save, 1.6 for 20,000 bytes
  ([where it goes](#where-the-time-goes)).
- Only the memory card in slot 1. No date on a save, no icon of your own, and the
  engine does not format cards.
- `exists` and `load` read the whole save; `free_space` asks the card. None of them is
  for every frame.
- Not done, and on the [roadmap](ROADMAP.md): how the save looks in the console's own
  browser, a loader's virtual memory card, a date on a save, an icon of your own, and the
  card in slot 2.

## The `saves` example

### What it shows

The smallest use of [a save by name](#a-save-by-name): it writes a save, reads it back,
replaces it, and checks what a missing save and a bad name report. Then two saves, one of
20,000 bytes, are [written in the background](#writing-while-the-game-goes-on) while a
square goes on moving. On a console the saves go to the memory card in slot 1. All you see
is the word SAVING and the square; the result is the twelve lines the program prints.

![The word SAVING in white on dark blue](images/examples/saves.png)
*`examples/saves`: the card is written while this is on screen.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc saves --run` |
| In a browser | `./x web saves --run` |
| On a console | `./x ps2 saves --release --run` |
| Its checks | `./x pc saves --test`, `./x web saves --test`, `./x ps2 saves --release --test` |

### Controls

None: it runs by itself, and no button is read.

### Its assets

None: the text uses the built-in font and the bytes of the save are made in code.

What it leaves behind is three saves, 26 KB in all. On a PC that is the folder
`saves/BASLUS-99011/` with the files `progress`, `large` and `small`, in the folder the program runs in (`target/pc/debug/saves/` with
`./x pc saves --run`); delete the folder to be rid of it. A test run
(`./x pc saves --test`) works in a temporary folder and leaves nothing.
On a console it is a save called "Save Test" on the card, which the console's browser
can delete like any other.

### A tour of the source

All of it is `examples/saves/src/lib.rs`.

**The app** is quoted at the top of [A save by name](#a-save-by-name): the engine's
plugin with the one for background saves, a background colour, the `Saves` resource,
`setup` once at `Startup`, the two halves of the test in `First`, the earliest schedule of
every frame, `slide` to move the square, and `written` in `Last` to note the messages.

**`setup`** spawns the word, and a square that `slide` moves four pixels a frame: it stands
still when the game does.

From `examples/saves/src/lib.rs`:

```rust
fn setup(mut commands: Commands) {
    commands.spawn((
        Text::new("SAVING", 3, Color(255, 255, 255)),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
    // ...
```

**`stand_still`** does nothing until frame 5 (`STORE_FRAME`), then does its half once. The
wait is the point: by frame 5 the word SAVING has been drawn, so it is what stands on the TV
while the card is written and the game stands still.

From `examples/saves/src/lib.rs`:

```rust
fn stand_still(
    stats: Res<FrameStats>,
    mut saves: ResMut<Saves>,
    mut background: ResMut<Background>,
) {
    if stats.frame != STORE_FRAME {
        return;
    }
    let t = &mut background.checks;
    // 300 bytes, and a second version of them.
    let first = pattern(300, 7, 251);
    let second = pattern(40, 13, 241);
```

[`FrameStats`](debugging/counters-and-example.md#frame-counters) is the engine's count of frames. The two
lists of bytes are patterns, not a real save: 300 bytes and then 40, so that the second
write is shorter than the first and a leftover tail of the first would be noticed. The
four calls that follow are quoted above. The rest asks three more questions:

From `examples/saves/src/lib.rs`, lines 127-135:

```rust
    t.check("the save exists", saves.exists("progress"));
    t.check(
        "a save that was never written is reported missing",
        saves.load("nothing").err() == Some(SaveError::NotFound),
    );
    t.check(
        "a name that is not a file name is refused",
                saves.store("a/b", &first) == Err(SaveError::BadName),
    );
```

**`in_background`** asks for the other saves on frame 10 and then looks on
([its code](#writing-while-the-game-goes-on)). When nothing is on its way any more it checks
what came of them, and `t.finish()` prints the count and ends the program
([Testing a game](testing.md#checks-that-run-the-same-everywhere)).

### What it checks

12 checks (`./x pc saves --test`); the program prints each with `ok` or `FAIL`:

- a save is written
- it reads back byte for byte
- a second write replaces it
- the newer, shorter save is what loads
- the save exists
- a save that was never written is reported missing
- a name that is not a file name is refused
- saves are taken on for the background, except by a bad name
- until it is written, a save loads as what is on its way
- they are written one after the other, with a message for each
- both read back byte for byte
- the game went on meanwhile (on a console: for many frames, none of them late)

The program ends when they are done.

The first two prove the round trip: what `load` returns is exactly what `store` was
given, all 300 bytes. The next two prove that a write replaces a save whole, even with
fewer bytes. The next three prove the answers a game relies on: `exists` is true for
what was stored, a first run is `NotFound` and not a panic, and a name with a slash is
refused before anything is written. The last five are about the background. Three saves are
asked for and two messages come: the small one was replaced before its turn. The last can
only fail on a console: on a PC a file is written in no time and there is nothing to go on
during. There 79 frames passed for the large save, with 2.9 ms of work in the longest.

### Ideas to change

Edits to `examples/saves/src/lib.rs`; `git checkout examples/saves` puts it back. The
rows of "Try changing" under [A save by name](#a-save-by-name) are not repeated here.

| Change | What happens |
|---|---|
| `STORE_FRAME: u32 = 5` becomes `9` | The first save is written four frames later; all 12 checks still pass. Keep it under `ASK_FRAME`, 10: the background half reads nothing of the first, but the order would no longer be the one the source tells |
| `saves.exists("progress"));` becomes `saves.list() == ["progress"]);` | The same check asked of `list()`: in a fresh folder the game's only save at that moment is `progress`. All 12 checks still pass (in a test run; with `--run` a second time `large` and `small` are there too) |
| `Text::new("SAVING", 3, ...)` becomes `Text::new("SAVING", 6, ...)` | The word is drawn twice as large (the second number is the scale of the built-in font, `Text::new`); the checks do not look at the picture |
| The title `"Save Test"` becomes a title of more than 32 characters | On a PC nothing. On a console the browser would show the first 32 (`icon_sys` in `crates/bevy_ps2/src/saves.rs` takes that many); not run on one |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 76 |
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 71 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 58 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 85 |
| [Disc images](disc-images.md#disc-images) | `"SLUS_990` at `src/lib.rs` line 60 |
| [A save by name](#a-save-by-name) | `Saves` at `src/lib.rs` line 60; `SaveError` at line 41 |
| [Writing while the game goes on](#writing-while-the-game-goes-on) | `store_in_background` at `src/lib.rs` line 147; `BackgroundSavesPlugin` at line 58; `SaveWritten` at line 211 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 39 |
- **Engine types:** [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`FrameStats`](reference.md#framestats),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SaveError`](reference.md#saveerror),
  [`Saves`](reference.md#saves), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Its 12 checks passed on a real PlayStation 2 with a real memory card (27 December 2026).

### Files

`examples/saves/src/lib.rs`. [The examples' gallery](gallery.md) runs it in a web page,
with its code beside it.

## Typed saves and versions

Bytes are what a card holds, but a game thinks in levels and coins. Writing the bytes
by hand works until the day a save is cut short by a console switched off during the
write, or comes from an older version of the game. A *typed save* is a type of your own
that says once how it is written and read; the engine wraps it so that anything that is
not a whole save of that kind comes back as an error.

Make your type [`SaveData`](reference.md#savedata):

From `examples/slots/src/lib.rs`, lines 49-78:

```rust
/// What a slot holds: the player's progress.
#[derive(Clone, Debug, PartialEq)]
struct Progress {
    level: u32,
    health: f32,
    name: String,
    /// New in version 2 of the save. A version 1 save has no coins: they count as 0.
    coins: u16,
}

impl SaveData for Progress {
    const TAG: [u8; 4] = *b"PRGS";
    const VERSION: u16 = 2;

    fn write(&self, save: &mut SaveWriter) {
        save.u32(self.level)
            .f32(self.health)
            .str(&self.name)
            .u16(self.coins);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress {
            level: save.u32()?,
            health: save.f32()?,
            name: save.str()?.into(),
            coins: if save.version() >= 2 { save.u16()? } else { 0 },
        })
    }
}
```

- `TAG` is four letters of your choice that say what kind of save this is. Give every
  type its own.
- `VERSION` is a number you raise whenever the fields change.
- `write` adds the fields in a fixed order; `read` takes them back *in the same order*.
  There are no field names in the save: the order is all there is.

With that, `saves.store_data(name, &value)` and `saves.load_data::<T>(name)` take and
return the type itself, and `value.to_bytes()` and `T::from_bytes(&bytes)` do the same
without a card (for a slot, or an autosave, below).

**What the engine adds.** 14 bytes go in front of your fields: the tag (4), the version
(2), the length of the fields (4) and a checksum of everything else (4; a CRC-32, a
number worked out from all the bytes, which no longer fits when one of them changes).
`from_bytes` and `load_data` check all four. Whatever is wrong (cut short, a byte
changed, another type's tag, a newer version, text that is not text, a `bool` that is
neither 0 nor 1) comes back as `SaveError::Damaged`. It is never a panic and never a
half-filled `Progress`.

**The fields a save can hold:**

| Field | Bytes | |
|---|---|---|
| `u8`, `bool` | 1 | |
| `u16` | 2 | |
| `u32`, `i32`, `f32` | 4 | an `f32` is stored bit for bit |
| `str` | 2 + its length | up to 65535 bytes; longer text is cut at a whole character |
| `bytes` | 4 + their length | anything else |

Anything else is made of these: an enum is a `u8`, a `Vec3` three `f32`s, a list a
`u16` count and then each item.

### When the save changes: versions

`Progress` above is at version 2: it gained `coins`. The last line of `read` is how an
old save still loads: the field is read only from saves that have it. `examples/slots`
writes a save the way version 1 did and checks it:

From `examples/slots/src/lib.rs`, lines 358-375:

```rust
    // What version 1 of this game wrote: no coins yet.
    let mut old = SaveWriter::new(Progress::TAG, 1);
    old.u32(5).f32(1.0).str("VETERAN");
    let _ = saves.store("old", &old.finish());
    let veteran = Progress {
        level: 5,
        health: 1.0,
        name: "VETERAN".into(),
        coins: 0,
    };
    t.check(
        "a save from an older version still loads",
        saves.load_data::<Progress>("old") == Ok(veteran),
    );
    t.check(
        "a save of another kind is refused",
        saves.load_data::<Settings>("old") == Err(SaveError::Damaged),
    );
```

This also shows the two halves without a type:
[`SaveWriter`](reference.md#savewriter) builds the bytes field by field and `finish()`
closes them with the length and the checksum;
[`SaveReader::new(&bytes, tag)`](reference.md#savereader) checks them and reads the
fields back.

A save from a version *newer* than the game (`version() > VERSION`) is `Damaged`: the
game cannot know what it means (`SaveData::from_bytes` in
`crates/bevy_ps2/src/savedata.rs`).

**A save from before the tag.** `examples/launches` once wrote eleven plain bytes. Its
`from_bytes` tries the typed save first and falls back to the old layout, so no player
loses a count:

From `examples/launches/src/lib.rs`, lines 77-91:

```rust
    /// `None` for anything that is not a save of this program.
    fn from_bytes(bytes: &[u8]) -> Option<Progress> {
        if let Ok(progress) = <Progress as SaveData>::from_bytes(bytes) {
            return Some(progress);
        }
        // What this program wrote before it had a checksum: the letters "LC", a
        // version of 1, then the two numbers, low byte first. Eleven bytes exactly.
        let [b'L', b'C', 1, l0, l1, l2, l3, p0, p1, p2, p3] = *bytes else {
            return None;
        };
        Some(Progress {
            launches: u32::from_le_bytes([l0, l1, l2, l3]),
            presses: u32::from_le_bytes([p0, p1, p2, p3]),
        })
    }
```

**Why not `serde`?** It was measured: `serde` with `postcard` added 7 KB to a web build
with two small types (2,844,219 to 2,851,371 bytes), so size is not the reason. The
reasons are that it brings three more crates and still no tag, version or checksum, and
that a format without field names cannot read an older save unless you keep the old
type around. If you want it for a large structure, put its bytes into one
`save.bytes(...)` field.

### Settings and defaults

| Item | What it is |
|---|---|
| `SaveData::TAG` | Four bytes that name the kind of save. No default: every type says its own |
| `SaveData::VERSION` | Raise it when the fields change |
| `write(&self, &mut SaveWriter)`, `read(&mut SaveReader)` | The fields, in the same order both ways |
| `to_bytes()`, `from_bytes(&bytes)` | Come with the trait: the whole save as bytes, and back, checked |
| `Saves::store_data(name, &value)`, `load_data::<T>(name)` | The same through the card |
| `SaveWriter::new(tag, version)` ... `.finish()` | By hand, without a type |
| `SaveReader::new(&bytes, tag)`, `.version()`, `.remaining()` | By hand; `remaining()` is the bytes of fields not read yet |

### Try changing

Edits to `examples/slots/src/lib.rs`; `./x pc slots --test` prints the 24 checks,
`git checkout examples/slots` puts the file back.

| Change | What you see | What the checks report |
|---|---|---|
| `const VERSION: u16 = 2;` becomes `1`: a field was added and the version was not raised | Slot 2 ends the run as LEVEL 10 with its coins in the summary, but the save in it has lost them | 20 passed, 4 failed: "a slot loads as the progress that was saved", the first two checks of the two copies, and the last autosave check. Every save is now marked version 1, so `read` skips the coins and gives 0 |
| In `read`, the line `coins: if save.version() >= 2 { save.u16()? } else { 0 },` becomes `coins: save.u16()?,` | Nothing different on screen | 23 passed, 1 failed: "a save from an older version still loads". The old save ends before the coins, which is `Damaged` |
| `SaveWriter::new(Progress::TAG, 1)` becomes `SaveWriter::new(Progress::TAG, 3)`: a save from a newer game | Nothing different on screen | 23 passed, 1 failed: "a save from an older version still loads". A version above the type's own is `Damaged` |
| The tag of `Settings`, `*b"SETT"`, becomes `*b"PRGS"`, the same as `Progress` | Nothing different on screen | 23 passed, 1 failed: "a save of another kind is refused". The progress save now loads as settings, with its bytes read as volumes |
| In `write` of `Progress`, swap the lines `.f32(self.health)` and `.str(&self.name)` (and leave `read` alone) | Nothing different on screen, and no panic | 20 passed, 4 failed: "a slot loads as the progress that was saved", the first two checks of the two copies, and the last autosave check |

### Common mistakes

- **`Damaged` for every save after an update of the game**: a field was added to `read`
  without a branch on `save.version()`, so old saves end before the new field.
- **Old saves load with nonsense in the new field, or new saves lose it**: the field
  was added but `VERSION` was not raised. The version is the only thing that tells the
  two layouts apart.
- **One type's save loads as another type**: both have the same `TAG`.
- **Fields come back swapped**: `read` does not take them in the order `write` put
  them. Keep the two functions next to each other.
- **A long name is cut**: a `str` field holds at most 65535 bytes, and a slot's summary
  64.

### Used in

Every example in which `SaveData`, `SaveWriter` or `SaveReader` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `SaveData` at `examples/gleamway/src/lib.rs` line 135; `SaveWriter` at line 139; `SaveReader` at line 143 | `Settings` and `Progress` are both `SaveData`, each with a tag of its own |
| [`launches`](assets/files.md#the-launches-example) | `SaveData` at `examples/launches/src/lib.rs` line 55; `SaveWriter` at line 59; `SaveReader` at line 63 | A typed `Progress` that still reads the eleven bytes it wrote before it had a tag |
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | `SaveData` at `examples/slots/src/lib.rs` line 59; `SaveWriter` at line 63; `SaveReader` at line 70 | `Progress` at version 2 reads a version 1 save, which is written by hand with `SaveWriter` |

### What it costs

- Console status: **run on a real PlayStation 2** (`slots`, `launches`).
- 14 bytes in front of every typed save. The checksum is worked out over the whole save
  on every write and every read, with a table of 16 numbers.
- `SaveWriter` allocates the save's bytes once; `SaveReader` allocates nothing: a `str`
  or `bytes` it returns is a slice of the bytes it was given.

## Writing while the game goes on

A memory card is slow. With `store` the game stands still until the card is done: the
picture freezes for the best part of a second at the smallest save. The console's main
processor has nothing to do meanwhile, though: the work is the I/O processor's. So the
engine can hand over one call at a time and draw frames until its answer is there.

### The smallest working code

For the [autosave](saves/slots-settings-autosave.md#an-autosave-with-its-notice) it is one
word. `examples/gleamway` has it:

From `examples/gleamway/src/lib.rs`:

```rust
        .insert_resource(Autosave::new(2, 50, 250).in_background())
```

Everything else of the autosave stays as it is; the notice is up for as long as the card is
busy, and `hold_frames` more.

For saves of your own, add [`BackgroundSavesPlugin`](reference.md#backgroundsavesplugin) and
ask for the background:

From `examples/saves/src/lib.rs`:

```rust
        let asked = saves.store_in_background("large", large());
        // This one waits for the first, and is replaced before its turn comes.
        let _ = saves.store_in_background("small", pattern(10, 1, 256));
        let _ = saves.store_in_background("small", pattern(60, 3, 256));
```

`store_in_background(name, bytes)` comes back at once; the card is written over the next
frames. It takes the bytes themselves (a `Vec<u8>`), not a borrow of them, because it keeps
them until they are on the card. The result comes later, as a message:

From `examples/saves/src/lib.rs`:

```rust
    for SaveWritten { name, result } in messages.read() {
        background
            .written
            .push((name.clone(), *result, stats.frame));
    }
```

On a console the 20,000 bytes of `large` took 79 frames (1.6 seconds), and the work of the
longest frame meanwhile was 2.9 ms. What a PC prints, where a file is written at once:

```text
in the background: 0 frames, 0 us of work in the worst; written [("large", Ok(()), 10), ("small", Ok(()), 10)]
```

### Things to know

- **The files are the same, in the same order**: the card is looked at, then come the
  folder and its icon files if they are missing, and the save last. `store` uses the same
  code and waits for it.
- **The errors are the same**; they come in the message (or in `Autosaved`) instead of being
  given back. Only `BadName` comes at once.
- **Several saves wait for each other.** One that has not begun is replaced by a newer one
  of the same name: the first `small` above is never written.
- **`load` gives what is on its way** until it is on the card. Reading *another* save waits
  for the one call the card is busy with, which can be a quarter of a second: read before
  you save, or after.
- **`store` and `delete` wait for everything in the background first**, and the game stands
  still meanwhile. So does a [settings](saves/slots-settings-autosave.md#settings-that-are-kept)
  write without `.in_background()`.
- **Show a notice until the message has come** (`saves.writing()`): the game looks as if
  nothing were going on, and the card must stay in all the same.
- **Ending the program waits** (`ps2_rt::platform::exit`, a panic too) for the file being
  written to be whole. A reset from outside does not wait: it is like switching off. Saves
  behind it in the line are lost: ask `writing()` first, or `finish()`.

**What it does not protect from:** the power going off during the write. That is
[the next part](#when-the-power-goes-off).

### Where the time goes

Measured on a PAL console with a real card, one autosave of 63 bytes in
`examples/gleamway`:

| What the card does | Time |
|---|---|
| Says how it is, and its free room | 28 to 108 ms |
| Finds and reads `icon.sys` (once in a run) | 28 ms |
| Opens the save, emptying the old one | 275 ms |
| Writes 63 bytes | 207 to 250 ms |
| Closes it, writing what it held back | 185 ms |
| **In all** | **850 ms** |

The first save of all, which makes the folder and its icon too, took 2.1 seconds.

### Settings and defaults

| Call | What it is |
|---|---|
| `Autosave::default().in_background()` | The autosave's write goes on over many frames |
| `store_in_background(name, bytes)` | `store`, over the next frames |
| `store_slot_in_background(slot, summary, stamp, &bytes)` | [`store_slot`](saves/slots-settings-autosave.md#save-slots), the same way |
| `writing()` | Whether a save is on its way |
| `finish()` | Waits for all of them, the game standing still |
| [`SaveWritten`](reference.md#savewritten) | The message for each: `name`, `result` |

### Try changing

Edits to `examples/saves/src/lib.rs`, run with `./x pc saves --release --test` (12 checks).

| Change | What you see | What the checks report |
|---|---|---|
| The first `store_in_background("small", ..)` becomes `"little"` | Three saves, three messages: `("large", ..), ("little", ..), ("small", ..)`. Nothing was replaced | 11 passed, 1 failed: "they are written one after the other, with a message for each" |
| `(Ps2Plugin, BackgroundSavesPlugin)` becomes `Ps2Plugin` | The program stops at its first frame with "Message not initialized": `written` reads `SaveWritten`, and nothing makes it known | No result |
| `let large = \|\| pattern(LARGE, 31, 253);` gets a line after it: `saves.pretend_card(Some(Err(SaveError::NoCard)));` | No save is written from the first frame on. The program prints `written [("large", Err(NoCard), 10), ("small", Err(NoCard), 10)]`: the error is in the message | 4 passed, 8 failed |
| Not run here: `.in_background()` taken out of `examples/gleamway/src/lib.rs`, on a console | The picture stands still as the notice comes up at the pond | |

### Common mistakes

- **Nothing is ever written, and no message comes**: `BackgroundSavesPlugin` is not in the
  game. (The autosave's `in_background` needs only `AutosavePlugin`.)
- **The game quits and the save is gone**: a request is not a write. Wait until `writing()`
  is false, or call `finish()`.
- **The picture freezes all the same**: something calls `store`, `delete` or `load` of
  another save while the card is busy.

### Used in

Every example in which `store_in_background`, `.in_background`, `BackgroundSavesPlugin` or
`SaveWritten` is found (looked for by `tools/doc-page.py index` in every example's code,
asset scripts and asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `.in_background` at `examples/gleamway/src/lib.rs` line 318 | The game's autosave: the pond and the figure go on while the card is written |
| [`saves`](#the-saves-example) | `store_in_background` at `examples/saves/src/lib.rs` line 147; `BackgroundSavesPlugin` at line 58; `SaveWritten` at line 211 | Two saves on one frame, 20,000 bytes and 60, the small one asked for twice, while a square goes on moving; `written` keeps what each message says and when it came |

### What it costs

- Console status: **run on a real PlayStation 2** with a real memory card (`saves`, 12 of
  12; the autosave of `gleamway`). On a PC and on the web a file is written at once, before
  the end of the frame, by the same calls.
- One question to the card a frame while a save is on its way, and nothing otherwise.
- The bytes of a save are kept until they are written.

## When the power goes off

A save is replaced by emptying the old file and writing the new one, with `store` and in
the background alike. That takes the card most of a second. If the console is switched off
in it, the old save is gone and the new one is not whole: `load_data` says `Damaged`, and
the player has lost everything.

### The smallest working code

One word keeps the old save until the new one is whole.

From `examples/slots/src/lib.rs`:

```rust
    let mut twice = Saves::new(GAME_ID, TITLE).in_two_copies();
```

In a game of your own that is the `Saves` resource, in `main`:
`.insert_resource(Saves::new("SLUS_990.21", "My Game").in_two_copies())`. Nothing else
changes: `store`, `load`, the slots, `Autosave` and `SettingsPlugin` are used as before.

### What happens on the card

For a save named `progress`:

1. It has two files, `progress` and `progress.2`. Each is a whole save, behind a number and
   a checksum.
2. A write reads both and finds the newest whole one: right checksum, highest number.
3. It writes to the *other* file, with the next number. The newest whole one is not touched.
4. If the write is cut short, that file's checksum is wrong, so it does not count. `load`
   takes the newest whole copy: the save before.
5. The next write goes to the broken file again, and mends it.

`examples/slots` cuts a write short and goes on. `saves` is the same folder without copies,
which sees the plain files; the newest copy is the third write, in the first file:

From `examples/slots/src/lib.rs`:

```rust
    let newest = saves.load("twice").unwrap_or_default();
    let _ = saves.store("twice", &newest[..newest.len() / 2]);
    let after_cut = twice.load_data::<Progress>("twice");
    let again = twice.store_data("twice", &Progress::of(4));
```

It prints the save before, and the next write works:

```text
two copies: after a cut Ok(Progress { level: 2, health: 0.5, name: "PLAYER 2", coins: 222 }), then Ok(())
```

### Things to know

- **Saves from before load as they did.** A plain file `progress`, written by a version of
  your game without this, counts as older than any copy. The first write leaves it alone and
  makes `progress.2`; only when that is whole is the plain one replaced.
- **Keep it once you have shipped it.** A version without `.in_two_copies()` takes the first
  file for a plain save, and `load_data` says `Damaged`.
- **`Damaged` can still come**: when the very first write of a save is cut short, there is
  nothing before it.
- **The notice stays necessary.** Two copies protect the save's own two files. That a card
  survives being pulled out while its driver updates the card's table of files is the
  driver's work, and has not been tried here.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Saves::new(..)` | one file a save | A write cut short loses the save |
| `.in_two_copies()` | off | Two files a save, names of up to 29 letters (instead of 31) |

### Try changing

Edits to `examples/slots/src/lib.rs`, run with `./x pc slots --test` (24 checks).

| Change | What you see | What the checks report |
|---|---|---|
| `.in_two_copies()` taken out | The program prints `two copies: after a cut Err(Damaged)`: the save is lost | 23 passed, 1 failed: "a write cut short leaves the save before it, and the next one works" |
| `&newest[..newest.len() / 2]` becomes `&newest[..newest.len() - 1]`: only the last byte is missing | The same line as before the change: a copy is whole or it does not count | All 24 pass |
| The line `let _ = saves.store("twice", &Progress::of(1).to_bytes());` taken out: no save from before | After the cut the first new save is there, level 3 or 2, by which file was cut | 22 passed, 2 failed: the first two checks of the two copies, which count on the old save |

### Common mistakes

- **`Damaged` after an update of the game**: the older version kept two copies and the new
  one does not. Put `.in_two_copies()` back.
- **`BadName` for a name that worked**: with two copies a name has 29 letters at most,
  because the second file's name is two longer.
- **The card is full sooner than counted**: every save takes its room twice.

### Used in

Every example in which `.in_two_copies` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | `.in_two_copies` at `examples/slots/src/lib.rs` line 379 | A save from before there were copies, two new ones, the newest cut in half, and what still loads |

### What it costs

- Console status: **passed on a console**, in `slots` (28 December 2026), where the newest
  copy is cut in half by the program and the one before it loads. The power itself has not
  been cut there. A unit test cuts the power at every step of a write and after every byte
  (`crates/bevy_ps2/src/save_job.rs`), from a plain save, one copy and two: the old save or
  the whole new one always loads.
- Twice the room on the card (at least 1 KB more a save), 22 bytes a copy, and two short
  reads for every `load` and every write.
- A game that does not ask for it does not have its code.

## What each platform does

The same calls, three places. This table is for looking things up.

| | PlayStation 2 | PC | Web |
|---|---|---|---|
| A save | A file in `mc0:/BA<ID>/` | A file in `saves/BA<ID>/` | An item in the page's `localStorage` |
| In the background | Over many frames | Written before the end of the frame | Written before the end of the frame |
| Deleting | The file is removed | The file is removed | The item is removed |
| `list()` | The folder is read | The folder is read | The page tells the game what is stored when it loads |
| `free_space()` | The card's free clusters (libmc's `mcGetInfo`) | Always 8 MB | Always 8 MB |
| `NoCard`, `NotFormatted` | From the card's driver | Only when pretended | Only when pretended |
| `CardFull` | Checked before the write | Only when pretended | When the browser refuses the write (its storage for a site is a few megabytes) |
| The icon files | Written with the first save | Not written | Not written |
| A date | None | None | None |

On the web, deleting and listing work without any new function the page has to offer: a
page with an older `ps2.js` still loads a newer game. With such a page a deleted save
leaves an empty item behind (it reads as an empty file, not as a missing one), and
`list()` knows only what was written since the page was opened; slots do not depend on
`list()`. An empty file can be stored: the page tells "store nothing" (an empty file)
from "remove" by whether the game gives an address with it.

## Related chapters

- [Assets and file names](assets.md): [the `launches` example](assets/files.md#the-launches-example),
  a small program that counts its starts in a typed save written by the autosave.
- [The `gleamway` game](examples/gleamway.md): one slot, a CONTINUE that loads it, an
  options screen whose sliders are kept, and an autosave into the slot.
- [Screens, menus and fades](ui.md): the menu a load screen or an options screen is
  made of.
- [Sound](audio.md): the volume groups that settings usually hold.
- [Disc images](disc-images.md): where the game ID comes from.
- [Testing a game](testing.md): the checks all of this is verified with.
- [Reference](reference.md#saves-1): every call of `Saves`, `SaveData`, `Autosave` and
  `SettingsPlugin`.
