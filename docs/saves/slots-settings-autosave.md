# Save slots, kept settings and an autosave

A real game keeps more than one save: three slots to choose from, the player's settings
whatever slot is played, and a save the game writes by itself. This page covers save
slots, settings that are kept, an autosave with its notice, and the `slots` example that
shows them together.

## Save slots

A load screen shows several saves to pick from: "SLOT 1  LEVEL 2", "SLOT 2  EMPTY". A
*slot* is a numbered save that carries, beside the game's own bytes, a line that says
what is in it and a number by which the newest slot is found for "continue". Slots are
methods of the [`Saves`](../reference.md#saves-1) resource: there is nothing to add.

Writing three of them:

From `examples/slots/src/lib.rs`, lines 263-274:

```rust
    // Slot 1 has been played longest: it is the one "continue" would pick.
    let games = [Progress::of(2), Progress::of(7), Progress::of(4)];
    let mut stored = true;
    for (slot, game) in games.iter().enumerate() {
        let result = saves.store_slot(
            slot as u8,
            &game.summary(),
            game.seconds(),
            &game.to_bytes(),
        );
        stored &= result.is_ok();
    }
```

`store_slot(slot, summary, stamp, &bytes)`:

- `slot` is numbered from 0. Slot 0 is the file `slot-0` in the game's folder, slot 1
  is `slot-1`, and so on; there can be as many as fit on the card.
- `summary` is a line of your own wording for the list, cut to 64 bytes
  ([`SUMMARY_MAX`](../reference.md#summary_max)).
- `stamp` is a number that only grows: the seconds played, or a count of saves. The
  slot with the highest stamp is the newest.
- the bytes are the game's own, here a [typed save](../saves.md#typed-saves-and-versions).

**The list.** `saves.slot(n)` says what is in one slot and `saves.slots(count)` gives
the first `count` of them. Each is a [`Slot`](../reference.md#slot): `Empty`, `Damaged`,
or `Used` with a [`SlotInfo`](../reference.md#slotinfo) (`summary`, `stamp`, and `size`,
the bytes of the game's own data). `examples/slots` turns each into a line of text:

From `examples/slots/src/lib.rs`, lines 503-515:

```rust
            Line::Slot(slot) if card_changed => {
                text.text = match saves.slot(*slot) {
                    Slot::Empty => format!("SLOT {}  EMPTY", slot + 1),
                    Slot::Damaged => format!("SLOT {}  DAMAGED", slot + 1),
                    Slot::Used(info) => format!(
                        "SLOT {}  {}  {}:{:02}",
                        slot + 1,
                        info.summary,
                        info.stamp / 3600,
                        info.stamp / 60 % 60
                    ),
                };
            }
```

The stamp is shown as hours and minutes played. **There is no date.** The console has a
clock, but this engine does not read it yet (PS2SDK reaches it through the disc drive's
driver, which nothing here links or has tried), and a date that only a PC and a browser
can give would make the slot list differ between platforms. Show the play time, as many
console games do.

`slot` and `slots` read every slot whole and check it, which is what lets them say
`Damaged`. On a memory card that is a moment per used slot: ask once when the screen
opens (the `card_changed` above), not every frame.

**Load, delete, continue.** `load_slot(n)` gives the game's bytes back, `delete_slot(n)`
empties the slot, and `newest_slot(count)` is the slot "continue" should load:

From `examples/slots/src/lib.rs`, lines 302-314:

```rust
    let deleted = saves.delete_slot(1);
    t.check(
        "a deleted slot is empty, and the others are not",
        deleted.is_ok()
            && saves.slot(1) == Slot::Empty
            && saves.load_slot(1) == Err(SaveError::NotFound)
            && matches!(saves.slot(0), Slot::Used(_))
            && saves.newest_slot(3) == Some(2),
    );
    t.check(
        "deleting it again reports that there is nothing",
        saves.delete_slot(1) == Err(SaveError::NotFound),
    );
```

**A bigger use.** `examples/gleamway` has one slot. Its title screen reads it once,
when the screen opens, for the line under the menu:

From `examples/gleamway/src/lib.rs`, lines 505-510:

```rust
    // What "continue" would load. Read once, when the screen opens.
    let slot = match saves.slot(0) {
        Slot::Used(info) => format!("SAVED: {}  {} MIN", info.summary, info.stamp / 60),
        Slot::Damaged => String::from("THE SAVE IS DAMAGED"),
        Slot::Empty => String::from("NO SAVE YET"),
    };
```

and CONTINUE loads it, with a sound of refusal for an empty or damaged slot:

From `examples/gleamway/src/lib.rs`, lines 547-555:

```rust
                // Whatever is wrong with the slot, `from_bytes` says so: no panic and no
                // half-filled progress.
                let progress = saves
                    .load_slot(0)
                    .and_then(|bytes| Progress::from_bytes(&bytes));
                let Ok(progress) = progress else {
                    audio.play(sounds.refuse, 255);
                    continue;
                };
```

### Settings and defaults

| Call | What it is |
|---|---|
| `store_slot(slot, summary, stamp, &bytes)` | Writes a slot (numbered from 0), replacing what was in it, a damaged save too |
| `load_slot(slot)` | The game's bytes back; `NotFound` for an empty slot, `Damaged` for a broken one |
| `delete_slot(slot)` | Empties it; `NotFound` if it was empty |
| `slot(slot)`, `slots(count)` | A [`Slot`](../reference.md#slot): `Empty`, `Used(SlotInfo)` or `Damaged` |
| `newest_slot(count)` | The slot among the first `count` with the highest stamp; `None` if none holds a whole save |
| [`SlotInfo`](../reference.md#slotinfo) | `summary`, `stamp`, and `size` in bytes of the game's own data |
| [`SUMMARY_MAX`](../reference.md#summary_max) | 64: a summary is cut to that many bytes, at a whole character |

### Try changing

Edits to `examples/slots/src/lib.rs`; `./x pc slots --run` to look,
`./x pc slots --test` for the 24 checks, `git checkout examples/slots` to put the file
back.

| Change | What you see | What the checks report |
|---|---|---|
| In `summary`, `"LEVEL {}  {} COINS"` becomes `"LEVEL {}  {} COINS AND A VERY LONG LINE THAT SAYS FAR TOO MUCH ABOUT THIS SAVE"` | Each slot's line runs off both edges of the screen; the summary in it ends after 64 characters | 23 passed, 1 failed: "the list shows each slot's summary, stamp and size": what comes back is the summary cut to 64 bytes |
| In `seconds`, `self.level * 600` becomes `600`: every slot has the same stamp | Every slot shows 0:10 | 23 passed, 1 failed: "the newest slot is found by its stamp". Among equal stamps the highest slot number wins (`Saves::newest_slot`), here slot 2 and not slot 1 |
| `let deleted = saves.delete_slot(1);` becomes `saves.delete_slot(3)`, a slot that was never written | Nothing different by the end | 22 passed, 2 failed: "a deleted slot is empty, and the others are not" (`delete_slot(3)` is `NotFound`) and "deleting it again reports that there is nothing" (that call now deletes slot 1 for the first time) |
| `Progress::of(2), Progress::of(7)` becomes `Progress::of(9), Progress::of(7)`: slot 0 has been played longest | SLOT 1 reads LEVEL 9, 999 COINS, 1:30 | 22 passed, 2 failed: "the newest slot is found by its stamp" and "a deleted slot is empty, and the others are not", which both expect another slot to be the newest |
| `for slot in 0..3u8 {` in `setup` becomes `0..4u8` | A fourth line, SLOT 4  EMPTY, under the three | All 24 checks still pass |

### Common mistakes

- **The load screen stutters**: `slots()` is called every frame. It reads every slot
  from the card each time. Call it when the screen opens and after a write.
- **"Continue" loads an old game**: the stamp does not grow. A level number goes back
  to 1 in a new game; seconds played in total, or a count of saves kept in the save
  itself, do not.
- **A damaged slot is shown as empty**: the list was built from `load_slot(n).is_ok()`.
  Use `slot(n)`: an empty slot and a damaged one are different answers, and the player
  should be asked before a damaged save is written over.
- **A save called `slot-0` of your own disappears**: slots are ordinary saves with
  those names. Do not `store` under `slot-<number>` yourself.

### Used in

Every example in which `Slot`, `SlotInfo` or `SUMMARY_MAX` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Slot` at `examples/gleamway/src/demo.rs` line 515 | One slot: its summary under the title menu, loaded by CONTINUE |
| [`slots`](#the-slots-example) | `Slot` at `examples/slots/src/lib.rs` line 173 | Three slots written, listed, loaded, one deleted, two damaged and written over |

### What it costs

- Console status: **run on a real PlayStation 2** with a real memory card (the 21 checks of
  `slots`, which read the folder and remove a file).
- A slot's file is the game's bytes plus 14 bytes, the stamp (4), the summary (2 and
  its length) and a length (4). Like every save it takes whole pieces of 1024 bytes on
  a card.
- `slots(count)` and `newest_slot(count)` each read `count` saves whole.
- There is no date: the engine does not read the console's clock yet.

## Settings that are kept

Volumes, an inverted camera and vibration belong to the player, not to one slot: they
should be the same whichever slot is loaded, and they should be there before the title
screen. [`SettingsPlugin`](../reference.md#settingsplugin) keeps a resource of yours in a
save of its own. It reads it before the game starts and stores it again a moment after
it changes. The options screen only changes the resource.

The resource is an ordinary [typed save](../saves.md#typed-saves-and-versions) with a `Default`,
which is what a new player gets:

From `examples/slots/src/lib.rs`, lines 109-153:

```rust
/// What the options screen sets. Kept apart from progress, in a save of its own.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
struct Settings {
    volumes: Volumes,
    invert_camera: bool,
    vibration: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            volumes: Volumes {
                master: 100,
                music: 80,
                effects: 90,
                voice: 100,
            },
            invert_camera: false,
            vibration: true,
        }
    }
}

impl SaveData for Settings {
    const TAG: [u8; 4] = *b"SETT";
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        let v = self.volumes;
        save.u8(v.master).u8(v.music).u8(v.effects).u8(v.voice);
        save.bool(self.invert_camera).bool(self.vibration);
    }
    // ...
}
```

(`Volumes` here is a struct of the example, four numbers from 0 to 100; `read` takes
the six fields back in the same order.) Then add the plugin, with the name of the save:

From `examples/slots/src/lib.rs`, lines 178-187:

```rust
fn main() {
    println!("slots");
    let mut settings = SettingsPlugin::<Settings>::new("settings");
    settings.settle_frames = SETTLE;
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(18, 22, 40)))
        .insert_resource(Saves::new(GAME_ID, TITLE))
        .add_plugins((AutosavePlugin, settings))
        .insert_resource(Autosave::new(LEAD, HOLD, INTERVAL))
```

That is all. The plugin

1. inserts `Settings::default()`;
2. reads the save `settings` before `Startup` and replaces the defaults if it is there
   and whole, so every `Startup` system already sees the player's values;
3. stores the resource again when it has changed *and then stayed the same* for
   `settle_frames` frames (25 unless you say otherwise; the example says 10). A volume
   slider moved ten steps is one write, not ten.

A system that changes the settings does nothing else. The example moves a slider three
frames running:

From `examples/slots/src/lib.rs`, lines 436-448:

```rust
    let frame = frame.0;
    if (CARD_FRAME..CARD_FRAME + 3).contains(&frame) {
        // Different in every run, whatever the last run stored.
        settings.volumes.music = (settings.volumes.music + 7) % 101;
        if frame == CARD_FRAME {
            settings.invert_camera = !settings.invert_camera;
        }
    }
    // A write `SETTLE` frames after the first change would be done by now: it is still
    // waiting, because the value moved twice more.
    if frame == CARD_FRAME + SETTLE + 1 {
        report.settings_waited = file.pending() && file.stored.is_none();
    }
```

`file` is the [`SettingsFile<Settings>`](../reference.md#settingsfile) resource, which
says how it went: `loaded` is `Some(Err(SaveError::NotFound))` on a first run and
`Some(Ok(()))` after; `stored` is the result of the last write; `pending()` is true
from a change until its write, so show "SAVING" while it is.

Only a real change is written. The plugin compares the resource's bytes with what is on
the card, so a system that writes the same value again, or moves a slider and moves it
back within the wait, causes no write (`keep_settings` in
`crates/bevy_ps2/src/autosave.rs`).

`examples/gleamway` has the options screen this is for: its sliders set
`settings.music`, `settings.effects` and `settings.voice`, and nothing in that screen
mentions the card.

### Written while the game goes on

A write takes 700 to 760 ms on the card measured, and the game stands still for it. On an
options screen nobody minds. Where a player can be back in the game before the write comes,
let it be written [while the game goes on](../saves.md#writing-while-the-game-goes-on), as
`gleamway` does:

From `examples/gleamway/src/lib.rs`:

```rust
        .add_plugins(SettingsPlugin::<Settings>::new("settings").in_background())
```

`SettingsFile::pending()` stays true until the bytes are on the card, so a notice that goes
by it is up for as long as it must be. No other plugin is needed.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `.in_background()` | off | The write goes on over many frames; the game does not stop for it |
| `SettingsPlugin::<T>::new(name)` | | The name of the save the resource `T` is kept in |
| `settle_frames` | 25 | Frames the resource must stay the same after a change before it is stored |
| `SettingsFile<T>::loaded` | `None` until tried | How reading went at the start; `Some(Err(SaveError::NotFound))` on a first run |
| `SettingsFile<T>::stored` | `None` | How the last write went |
| `SettingsFile<T>::pending()` | `false` | True from a change until its write (in the background: until that is done) |

### Try changing

Edits to `examples/slots/src/lib.rs`, as above.

| Change | What you see | What the checks report |
|---|---|---|
| `const SETTLE: u32 = 10;` becomes `100`: longer than the script's 90 frames | Nothing different on screen | 22 passed, 2 failed: "changed settings wait until they stop changing" and "then they are stored, and read back the same". The run ends before the write: the change is lost |
| `settings.settle_frames = SETTLE;` becomes `settings.settle_frames = 1;` | Nothing different on screen | 23 passed, 1 failed: "changed settings wait until they stop changing". Each of the three changes is written the frame after it |
| The two changes become writes of the same value: `settings.volumes.music += 0;` and `settings.invert_camera \|= false;` | The settings line shows the defaults: VOLUME 100 80 90 100, CAMERA NORMAL | 22 passed, 2 failed, the same two as in the first row: the resource was touched but its bytes are the same, so nothing is waiting and nothing is written |
| `saves.pretend_card(None);` becomes `saves.pretend_card(Some(Err(SaveError::NoCard)));` | As in the picture under [A save by name](../saves.md#a-save-by-name) | "then they are stored, and read back the same" fails: `file.stored` is `Some(Err(NoCard))`, which the program prints |
| `settings.settle_frames = SETTLE;` gets a line after it: `let settings = settings.in_background();` | Nothing different: a PC writes a file at once | All 24 checks pass |
| The tag `*b"SETT"` becomes `*b"PRGS"` | Nothing different on screen | See the fourth row under [Typed saves](../saves.md#typed-saves-and-versions): the settings' own three checks still pass |

### Common mistakes

- **The settings are the defaults in every run**: the game ended before the write. A
  change waits `settle_frames` frames; a player who switches off sooner loses it. Keep
  the wait short, and show `pending()`.
- **A changed default never reaches old players**: once a save `settings` exists it
  wins over `Default`. That is the point; for a new field use a new `VERSION` and a
  branch in `read`.
- **`loaded` is `Some(Err(NoCard))` on a PC**: the `Saves` resource was not inserted.
  Insert it before the app runs.
- **A damaged settings save**: the defaults stay in use, `loaded` says `Damaged`, and
  the next change writes a good save over it.
- **The TV standard does not change when the option does**: it cannot change while the
  game runs. Store it here and use it at the next start (see
  [Display options](../display.md#display-options-pal-ntsc-and-169)).

### Used in

Every example in which `SettingsPlugin` or `SettingsFile` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `SettingsPlugin` at `examples/gleamway/src/lib.rs` line 318; `SettingsFile` at `examples/gleamway/src/demo.rs` line 338 | The three volume sliders of the options screen, kept between runs |
| [`slots`](#the-slots-example) | `SettingsPlugin` at `examples/slots/src/lib.rs` line 180; `SettingsFile` at line 432 | A slider moved three frames running is one write, ten frames after the last change |

### What it costs

- Console status: **run on a real PlayStation 2** (the 21 checks of `slots`).
- A game that does not add the plugin runs none of it.
- The write is a few dozen bytes, but it is a write: 700 to 760 ms on the card measured,
  and the game stands still for it, unless they are written
  [in the background](#written-while-the-game-goes-on). (`gleamway` writes them so now; that
  has not run on a console yet.)
- Each frame in which the resource was touched, the plugin makes its bytes once to
  compare them (a small allocation); in other frames it does nothing.

## An autosave with its notice

A console game that saves by itself says so first, and asks that the memory card stay
in. Doing that by hand means: show the words, wait until they have been drawn, write,
keep the words up long enough to read, take them away, and do not do it again too soon.
[`Autosave`](../reference.md#autosave) does that waiting. The game only says *what* to
save, at a checkpoint.

Add [`AutosavePlugin`](../reference.md#autosaveplugin) beside the `Saves` resource (it is
in the `main` quoted [above](#settings-that-are-kept)), and spawn a line of text for
the notice:

From `examples/slots/src/lib.rs`, lines 231-236:

```rust
    // The autosave's notice: the engine fills in the words while it is due.
    commands.spawn((
        SaveNotice::new(NOTICE),
        Text::new("", 2, white),
        Transform::from_xyz(0.0, -160.0, 0.0),
    ));
```

[`SaveNotice`](../reference.md#savenotice) holds the words. The `Text` beside it is yours
to size, colour and place; the engine puts the words into it while they are due and
empties it afterwards. Then ask for a save:

From `examples/slots/src/lib.rs`, lines 453-464:

```rust
fn ask_for_autosaves(frame: Res<Frame>, mut autosave: ResMut<Autosave>) {
    let ask = |autosave: &mut Autosave, level: u32| {
        let game = Progress::of(level);
        autosave.request_slot(1, &game.summary(), game.seconds(), game.to_bytes());
    };
    match frame.0 {
        ASK_FRAME => ask(&mut autosave, 8),
        f if f == WRITE_FRAME + 1 => ask(&mut autosave, 9),
        f if f == WRITE_FRAME + 3 => ask(&mut autosave, 10),
        _ => {}
    }
}
```

`request_slot(slot, summary, stamp, bytes)` asks for a [slot](#save-slots);
`request(name, bytes)` for a [save by name](../saves.md#a-save-by-name). Either only notes what to
save. Then, by itself, after the game's `Update` systems in each frame:

1. once `interval_frames` (1500; half a minute at 50 Hz) have passed since the last
   write, the notice comes on. The first request of a run does not wait: there has been
   no write yet;
2. the notice is drawn for `lead_frames` frames (2; at least 1 is always used);
3. the save is written. The game stands still, with the notice on screen, unless the
   autosave was made [`.in_background()`](../saves.md#writing-while-the-game-goes-on);
4. the notice stays for `hold_frames` more frames (50), counting the frame of the
   write, so that it can be read even where a write takes no time;
5. an [`Autosaved`](../reference.md#autosaved) message carries the result, and
   `autosave.last()` keeps it.

With the example's timings (`Autosave::new(3, 10, 40)`: lead, hold, interval):

```text
frame      30   31   32   33   34 ... 42   43 ... 73   74   75   76 ... 85   86
request     8                   9 (36: 10)
notice     on   on   on   on   on     on   off    on   on   on   on     on   off
write                      slot 1 (level 8)                  slot 1 (level 10)
```

A request made while another waits replaces it: level 9 is never written, level 10 is.
So asking often is harmless: the newest data is what gets written, and never more often
than the interval.

React to the result once, where it arrives, not every frame:

From `examples/launches/src/lib.rs`, lines 174-181:

```rust
fn written(mut done: MessageReader<Autosaved>, mut card: ResMut<Card>) {
    for Autosaved(stored) in done.read() {
        if *stored == Err(SaveError::NoCard) {
            println!("no memory card to write to: counting goes on without saving");
        }
        card.stored = Some(*stored);
    }
}
```

If you draw the notice yourself (an icon, say), leave `SaveNotice` out and read
`autosave.showing()`, which is true exactly while the notice is due.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `lead_frames` | 2 | Frames the notice is drawn before the write. 0 counts as 1 |
| `hold_frames` | 50 | Frames it stays from the write on; 0 takes it away in the frame of the write |
| `interval_frames` | 1500 | The fewest frames from one write to the next |
| `.in_background()` | off | The game goes on while the card is written |
| `Autosave::new(lead, hold, interval)` | | The resource with other timings; insert it yourself and the plugin keeps it |
| `request(name, bytes)`, `request_slot(slot, summary, stamp, bytes)` | | What to save when the next write is due; replaces a request that waits |
| `showing()` | `false` | Whether the notice is due in this frame |
| `pending()`, `last()`, `writes()` | `false`, `None`, 0 | Whether a request waits; the last result; how many writes were tried |
| [`SaveNotice::new(words)`](../reference.md#savenotice) | | Component beside a `Text`: the words while the notice is due, empty otherwise |
| [`Autosaved`](../reference.md#autosaved) | | Message with the result of each write |

### Try changing

Edits to `examples/slots/src/lib.rs`, as above.

| Change | What you see | What the checks report |
|---|---|---|
| `const LEAD: u32 = 3;` becomes `0` | The notice comes one frame before the write, not none | 22 passed, 2 failed: "the first autosave is written when its notice has been up for 3 frames" and "the notice stays for 10 more frames, then goes". A lead of 0 counts as 1: the write is on frame 31 |
| `const HOLD: u32 = 10;` becomes `0` | The notice is gone in the frame of the write: a flash of three frames | All 24 checks still pass (the check of the hold has nothing left to look at) |
| Delete the line `SaveNotice::new(NOTICE),` in `setup` | No notice at all; the saves are written as before | 23 passed, 1 failed: "the notice's text holds the words exactly while it is due" |
| Delete the line `.insert_resource(Autosave::new(LEAD, HOLD, INTERVAL))`: the defaults 2, 50, 1500 | The notice is up from frame 30 to frame 81 (2 frames of lead, 50 of hold); slot 2 stays at LEVEL 8, because the second write would be due 1500 frames after the first | 21 passed, 3 failed: both checks of the first write's timing and "requests made right after wait for the interval, and the last one is written" |
| `const ASK_FRAME: u32 = 30;` becomes `60` | Everything about the autosave happens 30 frames later | All 24 checks still pass: every frame they look at is worked out from the constants |
| `saves.pretend_card(None);` becomes `saves.pretend_card(Some(Err(SaveError::NoCard)));` | The notice comes and goes as before, and slot 2 stays EMPTY | The program prints `frame 33: autosave Err(NoCard)` and `frame 76: autosave Err(NoCard)`: a failed write still counts, shows its notice and sends its message |

### Common mistakes

- **Nothing is written for half a minute**: that is the default interval after a write.
  The request is kept and written when the interval is over.
- **The save is one checkpoint behind**: `request` took the progress before the system
  that changes it had run. Ask after the change, in the same system or a later one.
- **The notice never shows**: the entity has a `SaveNotice` but no `Text`, or the text
  is off the screen. The engine only fills in the words.
- **The game quits right after `request`**: a request is not a write. Wait for
  `Autosaved`, or until `pending()` is false, before leaving.
- **A failure message that stays for ever**: it is shown from `autosave.last()` every
  frame. Show it for a while when `Autosaved` arrives.

### Used in

Every example in which `AutosavePlugin`, `Autosave`, `Autosaved` or `SaveNotice` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `AutosavePlugin` at `examples/gleamway/src/lib.rs` line 313; `Autosave` at `examples/gleamway/src/demo.rs` line 339; `Autosaved` at line 343; `SaveNotice` at line 346 | `Autosave::new(2, 50, 250)`: progress asked into slot 0 while playing, the notice in a `SaveNotice` text |
| [`launches`](../assets/files.md#the-launches-example) | `AutosavePlugin` at `examples/launches/src/lib.rs` line 117; `Autosave` at line 118; `Autosaved` at line 174 | `Autosave::new(1, 25, 50)`: the count is asked for at the start and after every press that changes it |
| [`slots`](#the-slots-example) | `AutosavePlugin` at `examples/slots/src/lib.rs` line 186; `Autosave` at line 187; `Autosaved` at line 470; `SaveNotice` at line 233 | Three requests, two writes; the notice's frames checked one by one |

### What it costs

- Console status: **run on a real PlayStation 2** (`slots`, `launches`).
- A game that does not add the plugin runs none of it.
- The game stands still during the write, with the notice on screen: 850 ms for 63 bytes.
  `.in_background()` draws frames meanwhile
  ([Writing while the game goes on](../saves.md#writing-while-the-game-goes-on)).
- The bytes of a request are kept until they are written: one allocation per request,
  made by the game when it calls `to_bytes()`.

## The `slots` example

### What it shows

Everything a game does with saves beyond one named save: three slots listed with their
summaries, one deleted, damaged saves told apart, settings in a save of their own, free
space, the card's errors, a save kept in two copies so that a write cut short leaves the one before it, and an autosave with its notice. The whole run is a script of
90 frames.

![Three save slots with their summaries and play times, a line of settings, and 8192 KB FREE](../images/examples/slots.png)
*`examples/slots` after the script: slot 2 was deleted and then written by the
autosave, at level 10.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc slots --run` |
| In a browser | `./x web slots --run` |
| On a console | `./x ps2 slots --release --run` |
| Its checks | `./x pc slots --test`, `./x web slots --test`, `./x ps2 slots --release --test` |

### Controls

None: it runs by itself: the whole run is a script, and no button is read.

### Its assets

None: everything is made in code, with the built-in font.

What it leaves behind is the folder `BASLUS-99012` (under `saves/` on a PC) with
`slot-0` to `slot-2`, `settings` and `old`. The next run deletes all but `settings` on
frame 3, and reads `settings` as a game would: so the second run with `--run` starts
with the music volume the first run left. A test run on a PC works in a temporary
folder, so there every run is a first run.

### A tour of the source

All of it is `examples/slots/src/lib.rs`.

**The app.** `main` is quoted under [Settings that are kept](#settings-that-are-kept)
as far as the plugins. The rest adds the script's own parts:

From `examples/slots/src/lib.rs`, lines 196-202:

```rust
        .init_resource::<Frame>()
        .add_systems(Startup, setup)
        .add_systems(First, |mut frame: ResMut<Frame>| frame.0 += 1)
        .add_systems(Update, (card_work, change_settings, ask_for_autosaves))
        .add_systems(PostUpdate, lines)
        .add_systems(Last, (watch, finish).chain())
        .run();
```

`Frame` counts frames from 1. The three `Update` systems each act on their own frames:
`card_work` on frame 3, `change_settings` on frames 3 to 5, `ask_for_autosaves` on
frames 30, 34 and 36. `lines` writes the text on screen. `watch` and `finish` run in
`Last`, after the engine's `PostUpdate` work, so that they see what is about to be
drawn. The frames are constants at the top:

From `examples/slots/src/lib.rs`, lines 35-47:

```rust
/// The script's frames. The card work is on `CARD_FRAME`, a few frames in so that the
/// screen says so; the settings are changed on that frame and the two after it.
const CARD_FRAME: u32 = 3;
/// Frames the settings must stay the same before they are written.
const SETTLE: u32 = 10;
/// The autosave: asked for on `ASK_FRAME`, with the notice `LEAD` frames ahead of the
/// write and `HOLD` after it, and `INTERVAL` frames between writes at least.
const ASK_FRAME: u32 = 30;
const LEAD: u32 = 3;
const HOLD: u32 = 10;
const INTERVAL: u32 = 40;
const WRITE_FRAME: u32 = ASK_FRAME + LEAD;
const END_FRAME: u32 = WRITE_FRAME + INTERVAL + LEAD + HOLD + 4;
```

**`setup`** notes the settings as the plugin read them (it has done so before
`Startup`), and spawns the title, a line of text for each slot, one for the settings,
one for the free space, and the notice.

**`card_work`**, on frame 3, is one long list of calls and checks, in this order: the
free space; clearing up what the last run left; three slots written, listed, one
loaded; slot 1 deleted; then damage. The damage is done the way a real card would do
it, by going under the slots to the plain saves they are:

From `examples/slots/src/lib.rs`, lines 325-343:

```rust
    // Damage: one byte of slot 0 changed, and slot 2 cut short, as a write that was
    // interrupted would leave it.
    let mut changed = saves.load("slot-0").unwrap_or_default();
    let cut_short = saves.load("slot-2").unwrap_or_default();
    if let Some(byte) = changed.last_mut() {
        *byte ^= 0x01;
    }
    let _ = saves.store("slot-0", &changed);
    let _ = saves.store("slot-2", &cut_short[..cut_short.len().saturating_sub(5)]);
    t.check(
        "a save with one byte changed is reported as damaged",
        saves.slot(0) == Slot::Damaged && saves.load_slot(0) == Err(SaveError::Damaged),
    );
    t.check(
        "a save cut short is reported as damaged",
        saves.slot(2) == Slot::Damaged
            && saves.load_slot(2) == Err(SaveError::Damaged)
            && saves.newest_slot(3).is_none(),
    );
```

One bit flipped in the last byte, and five bytes missing from the end: the checksum and
the length catch both. Both slots are then written again (a damaged slot can be written
over like an empty one), and the function ends with the old-version save, a save in
[two copies](../saves.md#when-the-power-goes-off) that is cut short, and the pretended card,
all quoted there or earlier.

**`change_settings`** and **`ask_for_autosaves`** are quoted under their features.

**`lines`** shows why reading the card is kept rare. It returns at once unless
something has changed:

From `examples/slots/src/lib.rs`, lines 495-500:

```rust
    // The card is only read when something on it has changed.
    let card_changed = frame.0 == CARD_FRAME || *writes != autosave.writes();
    *writes = autosave.writes();
    if !card_changed && !settings.is_changed() {
        return;
    }
```

`autosave.writes()` counts writes; when it moves, the slot lines are read again.

**`watch`** is the script's eye. At the end of every frame it notes whether the notice
was due and whether the text held the words, and takes in the `Autosaved` messages:

From `examples/slots/src/lib.rs`, lines 474-484:

```rust
    let frame = frame.0;
    if let Some(showing) = report.showing.get_mut(frame as usize) {
        *showing = autosave.showing();
    }
    if let Some(words) = report.words.get_mut(frame as usize) {
        *words = notices.iter().all(|text| text.text == NOTICE);
    }
    for Autosaved(result) in done.read() {
        println!("frame {frame}: autosave {result:?}");
        report.written.push((frame, *result));
    }
```

**`finish`**, on frame 90, makes the checks on the settings and the autosave from what
`watch` gathered, and reports.

### What it checks

24 checks (`./x pc slots --test`); the program prints each with `ok` or `FAIL`:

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
- with two copies, a save from before there were any loads, and so do new ones
- a write cut short leaves the save before it, and the next one works
- two copies are one save in the list, and are deleted together
- no card, an unformatted card and a full card each have their error
- settings were read at the start, or there were none yet
- changed settings wait until they stop changing
- then they are stored, and read back the same
- the first autosave is written when its notice has been up for 3 frames
- the notice stays for 10 more frames, then goes
- the notice's text holds the words exactly while it is due
- requests made right after wait for the interval, and the last one is written

What they prove, in groups:

- **Slots** (the first nine): a slot gives back the summary, stamp and bytes it was
  given; the newest is found by stamp alone; deleting empties one slot and no other;
  and the folder's list names the slots and hides the icon files.
- **Damage and versions** (the next four): one changed bit and five missing bytes are
  both `Damaged`, for `slot` and `load_slot` alike; a version 1 save loads with the new
  field at its default; a save with another tag is refused.
- **Two copies** (three): a plain save from before still loads; with the newest copy cut in
  half the one before it loads, and the next write mends the pair; the list names the save
  once ([When the power goes off](../saves.md#when-the-power-goes-off)).
- **The card** (one check): each pretended state gives its own error, and nothing is
  written in any of them.
- **Settings** (three): they were read before `Startup`; three changes in three frames
  are still unwritten 11 frames after the first; then one write, which reads back
  equal.
- **The autosave** (four): the write is on frame 33, three frames after the request,
  with the notice up from frame 30; the notice goes after frame 42; the text holds the
  words in exactly the frames `showing()` is true; and of two requests made right after
  a write, only the later is written, no sooner than 40 frames after the first write.

### Ideas to change

Edits to `examples/slots/src/lib.rs`; `git checkout examples/slots` puts it back. The
"Try changing" tables of the parts above have more, each with what the checks say:
[the card](../saves.md#a-save-by-name), [typed saves](../saves.md#typed-saves-and-versions),
[slots](#save-slots), [settings](#settings-that-are-kept),
[the autosave](#an-autosave-with-its-notice).

| Change | What happens |
|---|---|
| `const NOTICE: &str = ...` gets other words | The notice shows them. The checks compare the text with the same constant (`watch`), so they follow |
| `Text::new("", 2, white)` beside the `SaveNotice` becomes `Text::new("", 1, white)` | The notice is drawn at half the size: the `Text` is yours, the engine only fills in the words (`show_notice` in `crates/bevy_ps2/src/autosave.rs`) |
| In `lines`, `"{} KB FREE", bytes / 1024` becomes `"{} BYTES FREE", bytes` | On a PC the line reads 8388608 BYTES FREE (the run prints `free space: Ok(8388608)`) |
| Run it twice with `./x pc slots --run` | The second run starts from the settings the first one stored: the music volume is 0 at the start and 21 at the end, and the camera is back to NORMAL. Each run adds 7 three times and wraps at 101 (`change_settings`) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 211 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 183 |
| [Disc images](../disc-images.md#disc-images) | `"SLUS_990` at `src/lib.rs` line 27 |
| [The engine's place in the frame](../lifecycle/engine.md) | `PostUpdate` at `src/lib.rs` line 200 |
| [A save by name](../saves.md#a-save-by-name) | `Saves` at `src/lib.rs` line 185; `SaveError` at line 70 |
| [Typed saves and versions](../saves.md#typed-saves-and-versions) | `SaveData` at `src/lib.rs` line 59; `SaveWriter` at line 63; `SaveReader` at line 70 |
| [When the power goes off](../saves.md#when-the-power-goes-off) | `.in_two_copies` at `src/lib.rs` line 379 |
| [Save slots](#save-slots) | `Slot` at `src/lib.rs` line 173 |
| [Settings that are kept](#settings-that-are-kept) | `SettingsPlugin` at `src/lib.rs` line 180; `SettingsFile` at line 432 |
| [An autosave with its notice](#an-autosave-with-its-notice) | `AutosavePlugin` at `src/lib.rs` line 186; `Autosave` at line 187; `Autosaved` at line 470; `SaveNotice` at line 233 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 159 |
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

### Console status

21 checks passed on a real PlayStation 2 with a real memory card (27 December 2026). The
three of the two copies were added after that and have not run there yet.
On a console it makes about twenty small writes on frame 3, so the picture stands still
there for a few seconds.

### Files

`examples/slots/src/lib.rs`. [The examples' gallery](../gallery.md) runs it in a web page,
with its code beside it.
