# Files on the development machine, and files kept between runs

Most of a game's files are assets, found by name. Sometimes a game wants a file itself:
a log written while developing, a table read from the PC next to the console, a counter
kept between runs. This page covers reading and writing files directly, the `files`
example, and the `launches` example, which keeps its file the proper way: as a save.

## Files on the development machine

**Why:** an asset is a file the build prepared and the game only reads. Sometimes a
program wants any file at all, by its full path: to write a picture of the screen where
a test can find it, to leave a report, to read a file you dropped next to the program
without rebuilding. `ps2_rt::fs` reads and writes whole files by a path with the
*device* in front. With `host:` a game on the console reaches the development machine
over the network link.

### Reading and writing files directly

The smallest working code writes a file, reads it back and compares:

From `examples/files/src/lib.rs`, lines 12-19:

```rust
    let path = "host:files-test.tmp";

    // 10 000 bytes: more than one read chunk, and not a multiple of it.
    let data: Vec<u8> = (0..10_000u32).map(|i| (i * 7 + i / 256) as u8).collect();
    t.check("write host: file", fs::write(path, &data) == Ok(()));
    let back = fs::read(path);
    t.check("read it back", back.is_ok());
    t.check("contents identical", back.as_deref() == Ok(&data[..]));
```

- `fs::write(path, &bytes)` creates the file, or replaces it, with exactly those bytes.
- `fs::read(path)` gives the whole file as a `Vec<u8>`.
- Both return a `Result`. The error is an `fs::Error` holding the C library's negative
  code, or −1.

`fs` is `ps2_rt::fs`, part of the small runtime crate `ps2-rt`, which every game made
with `./x new` already depends on. It needs no Bevy and no plugin: the `files` example
is written without either.

**A bigger use: a picture of the screen.** Most examples that check their picture also
write it out, so that a person can look at what the console drew:

From `examples/cubes/src/lib.rs`, lines 158-159:

```rust
    let bytes: Vec<u8> = snap.pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
    let _ = ps2_rt::fs::write("host:cubes.raw", &bytes);
```

`let _ =` throws the result away on purpose: a game started from a disc has no `host:`,
and a picture that could not be saved must not stop it.

**Reading a file that is not an asset.** The `texels` example reads an optional file of
questions for the graphics chip, so that a new question needs no new build. A missing
file is simply no questions:

From `examples/texels/src/lib.rs`, line 258:

```rust
    let file = fs::read("host:probes.bin").unwrap_or_default();
```

**The rest of the module.** No example calls these; they are in
`crates/ps2-rt/src/fs.rs`:

| Call | What it does |
|---|---|
| `fs::File::open(path)` | Opens a file to read piece by piece: `read(&mut buffer)` fills the buffer and says how many bytes came (0 after the end), `seek(position)` moves, `size()` is the length |
| `fs::open_asset(name)` | The same for one of the game's own files, wherever the game was started from |
| `fs::list(path)` | The files in a folder (not its folders): each a name and a size, in no particular order |
| `fs::remove(path)` | Deletes a file; one that is not there is an error |
| `fs::make_dir(path)` | Creates a folder; one that is already there is not an error |
| `fs::asset(name)` | One of the game's own files, whole ([Assets by name](../assets.md#assets-by-name)) |

Reading piece by piece is how the engine plays [music](../audio/music.md#music-from-a-file) and
how a level is loaded behind a loading screen: 64 KB a frame, so that a frame can be
drawn in between (see [Levels and loading](../levels.md#a-loading-screen)). Each `read`
still waits for the device.

### Devices

| Path | Console | PC | Web |
|---|---|---|---|
| `host:name` | read and write, over ps2link | read and write, in the folder the game runs in | read: the game's assets, and what the game wrote earlier. Writing goes to the browser's storage |
| `mc0:/FOLDER/name` | the memory card (use [`Saves`](../saves.md) instead) | error | error |
| `mass:/name` | a USB stick | error | error |
| `cdrom0:\NAME;1` | the disc | error | error |
| `rom0:NAME` | the console's ROM | error | error |

Where a `host:` file really is:

| Started with | `host:dump.raw` is |
|---|---|
| `./x ps2 <game> --run` or `--test` | `target/ps2/<profile>/dump.raw`: the folder of the program, which is the folder the network link serves |
| `./x pc <game> --run` | `target/pc/<profile>/<game>/dump.raw` |
| `./x pc <game> --test` | in a temporary folder that is removed when the test ends |
| `./x web <game>` | in the browser's storage for the page, under the key `ps2:dump.raw` |

On a PC and the web every device but `host:` is an error, as it would be on a console
without that device. That is deliberate: a path that only a console has fails the same
way everywhere else, at once.

### Try changing

All in `examples/files/src/lib.rs` (`./x pc files --test`, 6 checks on a PC). The program
draws nothing, so what you see is its printed lines.

| Change | What you see | What the checks report |
|---|---|---|
| Write to the memory card's device: `"host:files-test.tmp"` becomes `"mc0:/files-test.tmp"` | The program prints its six lines as before. A PC has no memory card device, so the write is refused and nothing is there to read | 4 fail: "write host: file", "read it back", "contents identical", "empty file round trip" |
| Write into a folder that does not exist: `"host:files-test.tmp"` becomes `"host:nowhere/files-test.tmp"` | The write is refused: `fs::write` makes a file, not the folder it is in | The same 4 fail |
| Look for a "missing" file that exists: `fs::read("host:no-such-file.tmp")` becomes `fs::read("host:files-test.tmp")` | The file is there (empty, after the check before), so reading it is no error | 1 fails: "missing file is an error" |
| Read a file of this machine where the console's ROM was asked for: `fs::read("rom0:ROMVER")` becomes `fs::read(path)` | The same: a `host:` file is read where a refusal was expected | 1 fails: "a device this machine lacks is an error" |

### Common mistakes

- **Every read fails on a console started from a disc or a USB stick**: such a game has
  no `host:`. Read the game's own files with `fs::asset(name)` or the loaders, which
  look where the game was started from; keep `host:` for development.
- **`fs::write` fails with a folder in the path**: the folder is not there. `write` does
  not make folders; call `fs::make_dir` first.
- **A file written by a test is not there afterwards (PC)**: `--test` runs in a
  temporary folder. Use `--run`, and look in `target/pc/<profile>/<game>/`.
- **`fs::File::open` does not find, on the web, a file the game wrote**: on the web
  `File::open` looks only among the files the page handed over (`File::open` under
  `target_arch = "wasm32"` in `crates/ps2-rt/src/fs.rs`). `fs::read` finds both.
- **The game stands still while a large file is read**: every call waits for the
  device. Read piece by piece, a part each frame, behind a loading screen.
- **Saving the player's progress to `host:`**: the player has no development machine.
  Use [`Saves`](../saves.md), which writes to the memory card on a console, a folder on a
  PC and the browser's storage on the web
  ([the `launches` example](#the-launches-example)).

### Used in

Every example in which `fs` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bilin`](../measuring/pictures.md#the-bilin-example) | `fs` at `examples/bilin/src/lib.rs` line 765 | Writes each measured picture and a list of them, `bilin.txt` |
| [`blends`](../measuring/pictures.md#the-blends-example) | `fs` at `examples/blends/src/lib.rs` line 287 | Writes each test picture (`blend_NN.raw`) and a report, `blends.txt` |
| [`cubes`](../models.md#the-cubes-example) | `fs` at `examples/cubes/src/lib.rs` line 159 | Writes the checked picture as `cubes.raw` |
| [`dusk`](../lighting/examples.md#the-dusk-example) | `fs` at `examples/dusk/src/lib.rs` line 413 | Writes the checked picture as `dusk.raw` |
| [`files`](#the-files-example) | `fs` at `examples/files/src/lib.rs` line 16 | Writes a file, reads it back, compares; asks for a missing file and a missing device |
| [`fog`](../effects/fog.md#the-fog-example) | `fs` at `examples/fog/src/lib.rs` line 329 | Writes the checked picture as `fog.raw` |
| [`fullcolour`](../2d/pictures.md#the-fullcolour-example) | `fs` at `examples/fullcolour/src/lib.rs` line 126 | Reads each picture file once more with `fs::asset`, only to print its size |
| [`lantern`](../lighting/examples.md#the-lantern-example) | `fs` at `examples/lantern/src/lib.rs` line 698 | Writes the checked picture as `lantern.raw` |
| [`mist`](../effects/fog.md#the-mist-example) | `fs` at `examples/mist/src/lib.rs` line 497 | Writes the checked picture as `mist.raw` |
| [`models`](../models/materials.md#the-models-example) | `fs` at `examples/models/src/lib.rs` line 191 | Writes the checked picture as `models.raw` |
| [`oops`](../troubleshooting.md#the-oops-example) | `fs` at `examples/oops/src/lib.rs` line 35 | Reads a text asset with `fs::asset` |
| [`pictures`](../2d/pictures.md#the-pictures-example) | `fs` at `examples/pictures/src/lib.rs` line 169 | Writes the checked picture as `pictures.raw` |
| [`shades`](../measuring/pictures.md#the-shades-example) | `fs` at `examples/shades/src/lib.rs` line 265 | Writes each test picture (`shade_NN.raw`) and a list of them |
| [`sprites`](../2d/pictures.md#the-sprites-example) | `fs` at `examples/sprites/src/lib.rs` line 202 | Writes the checked picture as `sprites.raw` |
| [`texels`](../measuring/pictures.md#the-texels-example) | `fs` at `examples/texels/src/lib.rs` line 258 | Reads an optional file of questions, `probes.bin`; writes each picture and a list |
| [`triangle`](../measuring/pictures.md#the-triangle-example) | `fs` at `examples/triangle/src/lib.rs` line 51 | Writes the checked picture as `triangle.raw`, without Bevy |

### What it costs

- Console status: reading and writing `host:` files has **run on a real PlayStation 2**
  (`examples/files`). `fs::list` and `fs::remove` have run there on a memory card, through
  [saves](../saves.md) (`examples/slots`), not on `host:`.
- A game started from a disc or a USB stick has no `host:`.
- Each call waits for the device: the game stands still meanwhile. `fs::read` asks for
  the file's size first and takes memory for it once, so a file needs as much free
  memory as it is long.
- A path is at most 255 bytes.

## The `files` example

### What it shows

File access: it writes a file on the development machine, reads it back and compares.
It also asks for a file that is not there and for a device the machine may not have.
It draws nothing: it prints its lines and ends.

No picture: it draws nothing a picture could be taken of.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc files --run` |
| In a browser | `./x web files --run` |
| On a console | `./x ps2 files --release --run` |
| Its checks | `./x pc files --test`, `./x web files --test`, `./x ps2 files --release --test` |

### Controls

None: it prints its lines and ends.

### Its assets

None. It makes its 10,000 bytes in code, and the file it writes, `files-test.tmp`, is
left where `host:` is ([Devices](#devices)); it holds no bytes at the end.

### A tour of the source

One file, `examples/files/src/lib.rs`, 39 lines, and no `App`: this program does not use
Bevy. `ps2_rt::entry!(main)` makes `main` the start of the program on all three
platforms, and `Checks` collects the results.

The first three checks are [quoted above](#reading-and-writing-files-directly): write,
read, compare. The bytes are a pattern, not zeros, so that a file that arrived in the
wrong order or cut short cannot pass; 10,000 of them, because that is more than one
read from the device and not a whole number of reads.

Then the edges. A file of no bytes, and a file that is not there:

From `examples/files/src/lib.rs`, lines 20-27:

```rust
    t.check(
        "empty file round trip",
        fs::write(path, &[]) == Ok(()) && fs::read(path).as_deref() == Ok(&[][..]),
    );
    t.check(
        "missing file is an error",
        fs::read("host:no-such-file.tmp").is_err(),
    );
```

And one check that differs by platform. `cfg!(target_arch = "mips64")` is true only in
the build for the console, whose processor that is:

From `examples/files/src/lib.rs`, lines 28-38:

```rust
    // The console's ROM only exists on a console; elsewhere the device must report an error.
    let rom = fs::read("rom0:ROMVER");
    if cfg!(target_arch = "mips64") {
        t.check(
            "console ROM is readable",
            rom.map(|v| v.len() >= 14).unwrap_or(false),
        );
    } else {
        t.check("a device this machine lacks is an error", rom.is_err());
    }
    t.finish();
```

`t.finish()` prints the totals and ends the program with the status the test runners
wait for ([Testing a game](../testing.md)).

### What it checks

6 checks in a run on a PC (`./x pc files --test`); the program prints each with `ok` or
`FAIL`:

- write host: file
- read it back
- contents identical
- empty file round trip
- missing file is an error
- a device this machine lacks is an error

The source has 7 `.check(` calls: some run more than once, or only on some platforms.
The same six pass in a browser (`./x web files --release --test`).

What they prove:

- The first three prove that **bytes survive the trip** both ways, over more than one
  read.
- "Empty file round trip" proves that writing replaces a file (the 10,000 bytes are
  gone) and that an empty file is a file, not an error.
- "Missing file is an error" proves a wrong name is reported.
- The last proves the device in front of the path is honoured: on a PC and the web
  `rom0:` is refused; on a console the seventh check, "console ROM is readable", takes
  its place and reads the ROM's version text.

### Ideas to change

The table under [Try changing](#try-changing) has the edits; each is one string in
this file. One more that needs two lines:

| Change | What happens |
|---|---|
| Make the folder before writing into it: with the path `"host:nowhere/files-test.tmp"`, add `let _ = fs::make_dir("host:nowhere");` above the first check | The folder is there when the file is written, and `target/pc/<profile>/files/nowhere/files-test.tmp` exists after `--run`. All 6 checks pass, where without the `make_dir` line 4 fail |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](#files-on-the-development-machine) | `fs` at `src/lib.rs` line 16 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 11 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2.

### Files

`examples/files/src/lib.rs`. [The examples' gallery](../gallery.md) runs it in a web page,
with its code beside it.

## The `launches` example

### What it shows

A file the game writes for itself: a save that counts how many times the program has
been started, and how many times Cross has been pressed in all those runs together. It
is here as the proper way to keep something between runs, in place of writing to
`host:`. The save is a typed one that still reads an older layout, and it is written by
the autosave; those three things are taught in [Saves](../saves.md), and this section is a
tour of the program.

![A dark screen: LAUNCH COUNTER, THIS IS LAUNCH 1, X PRESSED 0 TIMES IN ALL, FIRST RUN: A NEW SAVE WAS MADE](../images/examples/launches.png)
*`launches` on its first run: no save was found, so one was made.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc launches --run` |
| In a browser | `./x web launches --run` |
| On a console | `./x ps2 launches --release --run` |
| Its checks | `./x pc launches --test`, `./x web launches --test`, `./x ps2 launches --release --test` |

Run it twice: the second run says `THIS IS LAUNCH 2`.

### Controls

| On the controller | On a PC keyboard | What it does |
|---|---|---|
| ✕ (Cross) | Space | Counts a press and saves |
| △ (Triangle) | F | Starts counting from nothing again, and saves |

Nothing plays by itself. The checks run at frame 6 without any button; the buttons work
before and after.

### Its assets

None: everything is made in code. What it *writes* is one save named `progress`:

| Platform | Where the save is |
|---|---|
| Console | the memory card in slot 1, folder `BASLUS-99021` |
| PC | `saves/BASLUS-99021/` in the folder the program runs in (`target/pc/<profile>/launches/` with `--run`; a temporary folder with `--test`, so every test is a first run) |
| Web | the browser's storage for the page |

### A tour of the source

One file, `examples/launches/src/lib.rs`, 289 lines.

**What is kept.** Two numbers, and the order they are written in. There is no general
serialiser here: `write` puts the fields out one by one and `read` takes them back in
the same order. The engine puts a tag, a version and a checksum in front
([Typed saves and versions](../saves.md#typed-saves-and-versions)).

From `examples/launches/src/lib.rs`, lines 55-69:

```rust
impl SaveData for Progress {
    const TAG: [u8; 4] = *b"LCNT";
    const VERSION: u16 = 1;

    fn write(&self, save: &mut SaveWriter) {
        save.u32(self.launches).u32(self.presses);
    }

    fn read(save: &mut SaveReader) -> Result<Self, SaveError> {
        Ok(Progress {
            launches: save.u32()?,
            presses: save.u32()?,
        })
    }
}
```

**A save from before still loads.** The first version of this program wrote eleven
bytes by hand, without a checksum. `from_bytes` tries the new layout first and then
that one, and refuses everything else:

From `examples/launches/src/lib.rs`, lines 78-91:

```rust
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

**The `App`.** `Saves::new` names the game: the ID its folder on the memory card is
named after, and the title the console's browser shows. `AutosavePlugin` and an
`Autosave` do the writing. Four systems run each frame in a fixed order (`.chain()`);
`checks` is in `First`.

From `examples/launches/src/lib.rs`, lines 111-124:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(Color(16, 30, 44)))
        .insert_resource(Saves::new(GAME_ID, TITLE))
        // The notice one frame ahead of a write and half a second after it; a write a
        // second at most, however fast the button is pressed.
        .add_plugins(AutosavePlugin)
        .insert_resource(Autosave::new(1, 25, 50))
        .init_resource::<Progress>()
        .init_resource::<Card>()
        .add_systems(Startup, setup)
        .add_systems(Update, (load_once, written, buttons, lines).chain())
        .add_systems(First, checks)
        .run();
```

**`load_once`** runs on frame 3; the frames before it show `LOADING`. A missing save
is the normal first run and not an error; so is a file by that name that is not a save
of this program. It counts this launch and asks for the new numbers to be written:

From `examples/launches/src/lib.rs`, lines 159-168:

```rust
    let loaded = match saves.load(SAVE) {
        // Something by that name that this version did not write counts as no save.
        Ok(bytes) => Progress::from_bytes(&bytes).ok_or(SaveError::NotFound),
        Err(error) => Err(error),
    };
    println!("loaded: {loaded:?}");
    *progress = loaded.unwrap_or_default();
    progress.launches += 1;
    card.loaded = Some(loaded);
    autosave.request(SAVE, progress.to_bytes());
```

`autosave.request` does not write. The engine writes one frame later, so that the frame
on screen during the slow write already says `SAVING`
([An autosave with its notice](../saves/slots-settings-autosave.md#an-autosave-with-its-notice)).

**`written`** reads the engine's `Autosaved` message and notes how the write went; with
no memory card it prints a line and the game carries on without saving. **`buttons`**
changes the numbers on ✕ and △ and asks for a save when they changed. **`lines`**
rewrites the four lines of text when something changed; the status line is chosen from
what happened so far:

From `examples/launches/src/lib.rs`, lines 231-237:

```rust
            Line::Status => match (card.loaded, saving, card.stored) {
                (None, ..) => "LOADING".into(),
                (_, true, _) => "SAVING - DO NOT REMOVE THE MEMORY CARD".into(),
                (_, _, Some(Err(_))) => "NO MEMORY CARD: NOT SAVED".into(),
                (Some(Err(_)), ..) => "FIRST RUN: A NEW SAVE WAS MADE".into(),
                _ => "SAVED".into(),
            },
```

**`checks`** runs at frame 6, when the read and the first write are done. The last
check makes a second `Saves`, as the next run of the program will, and reads through
it.

### What it checks

6 checks (`./x pc launches --test`); the program prints each with `ok` or `FAIL`:

- a save's bytes turn back into what was saved
- bytes that are not a save are refused
- the first read found a save or reported none
- this launch was counted
- the save was written
- a later run finds this launch on the card

What they prove:

- The first two prove the layout without touching a card: what `write` puts out, `read`
  takes back; another version's bytes and a save cut short are refused.
- "The first read found a save or reported none" proves that both a first run and a
  later run are handled, and that nothing else (no card, a damaged card) happened in
  the test.
- "This launch was counted" proves the number went up by one from what was read.
- The last two prove the write happened and that what is stored is what the game holds
  now.

### Ideas to change

The first three were run with `./x pc launches --test`, where every run is a first run
(the save folder is a temporary one).

| Change | What happens |
|---|---|
| `const LOAD_FRAME: u32 = 3;` becomes `7` | The read comes after the checks, which look at frame 6. The screen still says `LOADING` then, and the program prints `launch 0, 0 presses; read None, write None`. 4 fail: "the first read found a save or reported none", "this launch was counted", "the save was written", "a later run finds this launch on the card" |
| `Autosave::new(1, 25, 50)` becomes `Autosave::new(10, 25, 50)` | The first number is how many frames the notice is up before the write. With ten, nothing has been written when the checks look (`write None`); the launch is counted in memory only. 2 fail: "the save was written" and "a later run finds this launch on the card" |
| `progress.launches += 1;` becomes `progress.launches += 2;` | The first run says `THIS IS LAUNCH 2`. What is saved is what the game holds, so only the count is wrong. 1 fails: "this launch was counted" |
| In `buttons`, `gamepad.just_pressed(GamepadButton::South)` becomes `gamepad.pressed(GamepadButton::South)` | Holding ✕ counts a press every frame. The save does not follow at that pace: a request made while another waits replaces it, and the autosave writes once in 50 frames at most (its third number). All 6 checks still pass, because no button is held in a test (from the code of `buttons`, not from a run) |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 138 |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 150 |
| [Disc images](../disc-images.md#disc-images) | `"SLUS_990` at `src/lib.rs` line 40 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 184; `GamepadButton` at line 196 |
| [A save by name](../saves.md#a-save-by-name) | `Saves` at `src/lib.rs` line 114; `SaveError` at line 63 |
| [Typed saves and versions](../saves.md#typed-saves-and-versions) | `SaveData` at `src/lib.rs` line 55; `SaveWriter` at line 59; `SaveReader` at line 63 |
| [An autosave with its notice](../saves/slots-settings-autosave.md#an-autosave-with-its-notice) | `AutosavePlugin` at `src/lib.rs` line 117; `Autosave` at line 118; `Autosaved` at line 174 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 247 |
- **Engine types:** [`Autosave`](../reference.md#autosave),
  [`AutosavePlugin`](../reference.md#autosaveplugin),
  [`Autosaved`](../reference.md#autosaved), [`ClearColor`](../reference.md#clearcolor),
  [`Color`](../reference.md#color), [`FrameStats`](../reference.md#framestats),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SaveData`](../reference.md#savedata),
  [`SaveError`](../reference.md#saveerror), [`SaveReader`](../reference.md#savereader),
  [`SaveWriter`](../reference.md#savewriter), [`Saves`](../reference.md#saves),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Its 6 checks passed on a real PlayStation 2 on 27 December 2026.

### Files

`examples/launches/src/lib.rs`. [The examples' gallery](../gallery.md) runs it in a web
page, with its code beside it.
