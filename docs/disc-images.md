# Disc images and OPL

A *disc image* is one file that holds everything a PlayStation 2 game disc would hold:
the program, the sound driver and every asset (a picture, a model, a sound: any file
the game reads). You want one when the console has no network cable to your machine:
a *loader* such as Open PS2 Loader (OPL), a program on the console that starts games
from a USB drive or a network share, starts the image like any game.

```sh
./x ps2 rally --release --iso        # → target/ps2/release/rally.iso
```

> **Status: built for the console, not run on one yet.** The image builder exists and
> its layout is the standard one, but starting an image on a console has **not been
> verified by this project** ("Known limits" in the [roadmap](ROADMAP.md); verifying it
> is part of the roadmap's "Standing alone" milestone). The examples are tested on a
> console over the network instead. If you try an image, please report what happened.

Nothing in this chapter can be tried on a PC or in a browser: an image is made by the
console build, which needs Docker (a tool that runs the PlayStation 2 compiler in a box
of its own, see [Getting started](getting-started.md#what-you-need)). Every statement
below was checked by reading `x`, `tools/make-iso.sh` and `crates/ps2-rt/src/fs.rs`;
the names in the tables were worked out by running the naming rule by itself.

## In this chapter

- [Disc images](#disc-images): the command, what it does, what is on the disc, the
  game's ID, what to change and what goes wrong.
- [Starting it with OPL](#starting-it-with-opl).
- [Burning a disc](#burning-a-disc), [what you hand out with it](#what-you-hand-out-with-it)
  and [running without a disc image](#without-a-disc-image).

## Disc images

Add `--iso` to a console build. `./x` then does what it does for every console build
(compile, link, check the program's size, prepare the assets) and one thing more: it
reads the game's ID from the game's `Cargo.toml` and calls the image builder.

From `x`, lines 371-373:

```sh
iso)   # The game's ID: `id = "SLUS_990.42"` under [package.metadata.ps2] in its Cargo.toml.
       ID=$(toml "$HOME_DIR/Cargo.toml" 'package\.metadata\.ps2' id)
       tools/make-iso.sh "$ELF" "$ASSETS" "$OUT/$NAME.iso" $ID ;;
```

`$ELF` is the program the build has just made (`target/ps2/release/rally.elf`),
`$ASSETS` the folder of prepared assets (`target/assets/rally/`), and the third word is
where the image goes. `tools/make-iso.sh` collects the files in a temporary folder and
has `xorriso`, a disc-writing tool inside the Docker image, write them as one file:

From `tools/make-iso.sh`, lines 16-18:

```sh
cp "$ELF" "$ROOT/$ID"
printf 'BOOT2 = cdrom0:\\%s;1\r\nVER = 1.00\r\nVMODE = PAL\r\n' "$ID" > "$ROOT/SYSTEM.CNF"
[ -f "$(dirname "$ELF")/audsrv.irx" ] && cp "$(dirname "$ELF")/audsrv.irx" "$ROOT/AUDSRV.IRX"
```

Line by line: the program is copied under the game's ID as its name; `SYSTEM.CNF`, the
three-line file a console reads first, is written to name that program; and the sound
driver that every console build leaves beside the program is copied in capitals. After
that every asset is copied under a short name, and the script ends with one line:
`built <file> (<size> KiB, game ID <id>): <the files on the disc>`.

### What is on the disc

For `rally` with the ID `SLUS_990.02`:

```text
rally.iso
├── SYSTEM.CNF        BOOT2 = cdrom0:\SLUS_990.02;1
│                     VER = 1.00
│                     VMODE = PAL
├── SLUS_990.02       the program (rally.elf under another name)
├── AUDSRV.IRX        the sound driver
├── 7DE68CF5.SCN      an asset: the game's levels/LVL_Circuit.scn
└── …                 every other asset, each under such a name
```

| File on the disc | What it is |
|---|---|
| `SYSTEM.CNF` | Three lines that tell the console which program to start (`BOOT2`), a version, and a video mode (`VMODE = PAL`) |
| `SLUS_990.02` | The program (the `.elf`), named after the game's ID |
| `AUDSRV.IRX` | The sound driver, from PS2SDK (the open development kit the engine links with), unchanged |
| `7DE68CF5.SCN`, `….QOI`, `….WAV` | The game's assets, each under a short name worked out from its path |

Three things follow from this layout.

**The game's code does not change.** A game asks for a file by its long name
(`levels/LVL_Circuit.scn`), and the engine turns that into the place the game was
started from:

From `crates/ps2-rt/src/fs.rs`, lines 43-47:

```rust
match crate::platform::home() {
    Home::Host => format!("host:{name}"),
    Home::Disc => format!("cdrom0:\\{};1", disc_name(name)),
    Home::Usb => format!("mass:{name}"),
}
```

A loader starts the program with a path that begins with `cdrom0:`, so `home()` answers
`Home::Disc` and every asset is read from the disc. The same program started over the
network reads the same files from your machine (`host:`).

**Names are short and flat.** A disc's file names are 8 characters, a dot and 3 more,
with no folders, so each asset is stored under eight hex digits of a checksum of its
path plus the first three characters of its extension. The image builder and the engine
work out the same name, and you keep your long names and folders. The rule, with
examples and its one trap (capitals do not count), is in
[Assets: names on a disc](assets.md#names-on-a-disc).

**`VMODE = PAL` decides nothing.** The engine sets the video mode from the console's
own region when the game starts (or from what the game asked for, see
[Display options](display.md#pal-or-ntsc)), whatever that line says.

### The game ID

Every PlayStation 2 game has an ID of the form `SLUS_990.10`. The program on the disc
is named after it, loaders list the game by it, and the folder of the game's saves on a
*memory card* (the console's small storage card) carries it too. Give your game its own
in its `Cargo.toml`:

From `examples/gleamway/Cargo.toml`, lines 9-11:

```toml
# The game's ID: names the program on a disc image and the folder of its saves.
[package.metadata.ps2]
id = "SLUS_990.30"
```

and use the same ID in the game's code if it saves:

From `examples/gleamway/src/lib.rs`, lines 50-316:

```rust
/// The disc's ID (also in `Cargo.toml`): it names the folder of the saves.
const GAME_ID: &str = "SLUS_990.30";
const TITLE: &str = "Gleamway";
// ...
        .insert_resource(Saves::new(GAME_ID, TITLE))
```

Nothing ties the two together but you: `./x` reads the `Cargo.toml` and the program
reads its constant. [`Saves`](reference.md#saves-1) is explained in [Saves](saves.md).
Homebrew (games made by hobbyists) made with this project uses the range `SLUS_990.xx`;
the examples that have an ID are listed under [Used in](#used-in).

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `--iso` | off | Also makes `target/ps2/<debug or release>/<game>.iso`. Console builds only |
| `id` under `[package.metadata.ps2]` | `SLUS_990.10` | The name of the program on the disc. Use the same ID in `Saves::new` |
| `PS2DEV_IMAGE` (environment variable) | `ps2dev-local` | The Docker image that holds `xorriso` and the sound driver |
| `tools/make-iso.sh <program.elf> <assets> <out.iso> [game-id]` | | What `--iso` calls; you can run it by hand on any console program |

All of them are also in [Settings](settings.md#1-the-options-of-x).

### Try changing

None of these could be run here (no Docker, no console): each row names the code that
decides.

| Change | What you see | What decides |
|---|---|---|
| Leave `id` out of the `Cargo.toml` | The program on the disc is `SLUS_990.10`, and `SYSTEM.CNF` names that. Two of your games then look like one game to a loader | `ID=${4:-SLUS_990.10}` in `tools/make-iso.sh`; `x` passes nothing when the key is missing |
| `id = "SLUS_990.42"` | The program is `SLUS_990.42`, the first line of `SYSTEM.CNF` is `BOOT2 = cdrom0:\SLUS_990.42;1`, and the disc's volume name is `SLUS99042` | `tools/make-iso.sh`: `cp "$ELF" "$ROOT/$ID"`, the `printf`, and `tr -d '._'` for the volume name |
| `--iso` without `--release` | A debug program on the image, in `target/ps2/debug/<game>.iso`. It is larger and slower; a console wants the release build | `OUT=$T/ps2/$PROFILE` in `x` |
| `./x ps2 game --release --iso --test` | No image: `--run`, `--test` and `--iso` exclude each other and the last one given wins, so this only runs the test | the `for arg` loop in `x` sets one `ACTION` |
| `./x ps2 game --release --opt=all --iso` | Refused before anything is built: `--opt=all builds (and with --test runs) each setting in turn; --run and --iso take one setting` | the check on `OPT` in `x` |
| Add an asset `notes` (no extension), or `art/Hamlet.blend` | On the disc they are `83815ECA` and `54CCEA7D.BLE`: no dot without an extension, three characters at most with one | the Python lines of `tools/make-iso.sh`; `disc_name` in `crates/ps2-rt/src/fs.rs` gives the same |
| Two assets whose paths differ only in capitals, or that happen to get the same checksum | The build stops: `make-iso: <one> and <other> get the same disc name; rename one of them` | the `seen` table in `tools/make-iso.sh` |
| A game with no `assets/` folder | An image with `SYSTEM.CNF`, the program and `AUDSRV.IRX` only | `if [ -d "$ASSETS" ]` in `tools/make-iso.sh` |

### Common mistakes

- **Docker is not installed, or its image is missing:** `./x ps2` stops with a line
  that says which, before it compiles anything. Build the image once as
  [Getting started](getting-started.md#first-run-a-playstation-2) describes.
- **The save folder has another name than the disc:** the `id` in `Cargo.toml` and the
  ID given to `Saves::new` are two separate texts. Keep them equal.
- **Two games show up as one in the loader:** both were built without an `id` and are
  `SLUS_990.10`. Give each its own.
- **A file is "not found" only when started from a disc:** the game opens it with a
  path of its own (`host:…`) and not by name. Read a game's files with the functions
  that take a name ([Assets](assets.md#how-a-game-finds-its-files)).
- **`--iso` on `./x pc` or `./x web`:** there is no such thing; the game is built and
  no image is made.

### Used in

Every example in which `"SLUS_990` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](examples/gleamway.md) | `"SLUS_990` at `examples/gleamway/src/lib.rs` line 51 | `SLUS_990.30`: the constant handed to `Saves::new`, so the folder of its saves has the disc's ID |
| [`launches`](assets/files.md#the-launches-example) | `"SLUS_990` at `examples/launches/src/lib.rs` line 40 | `SLUS_990.21`: the constant handed to `Saves::new`, under which it keeps its count of launches |
| [`saves`](saves.md#the-saves-example) | `"SLUS_990` at `examples/saves/src/lib.rs` line 24 | `SLUS_990.11`, written straight into `Saves::new` |
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | `"SLUS_990` at `examples/slots/src/lib.rs` line 26 | `SLUS_990.12`: the constant handed to `Saves::new` for its three slots |

These are the examples that name their ID in code, because they save. Each has the same
ID as `id` in its `Cargo.toml`; [`rally`](examples/rally.md) (`SLUS_990.02`) and
[`scene`](examples/scene.md) (`SLUS_990.03`) have an `id` there and nothing in code. No
example is *about* disc images: any of them becomes one with `--iso`.

### What it costs

- Console status: **built for the console, not run on one yet.** The roadmap lists
  "booting from a disc image has not been verified on a console" among its known limits,
  and that is what this chapter goes by.
- The image is the program plus the assets plus the sound driver and the disc's own
  tables: the script's last line prints its size in KiB. No size was recorded in the
  repository.
- It needs Docker, as every console build does.
- Nothing is added to the program: the code that reads `cdrom0:` is in every console
  program already.

## Starting it with OPL

[Open PS2 Loader](https://github.com/ps2homebrew/Open-PS2-Loader) (OPL) starts disc
images from a USB drive, a network share or an internal disk. How to set OPL up is
OPL's own subject; the image goes where OPL looks for DVD images (the `DVD` folder of
its drive or share), and OPL lists it by the game ID inside it.

- Some OPL versions want the file named after its ID as well, in the form
  `SLUS_990.42.My Game.iso`. If the game does not show up, name it that way.
- OPL can give a game a virtual memory card; `Saves` writes to it as to a real one (not
  verified yet, as above).
- A USB drive for OPL must not be fragmented; copy the image to a freshly formatted one.

## Burning a disc

The image is an ordinary ISO 9660 file system (the standard layout of data discs) and
can be written to a disc, but a console only starts discs it accepts, which a burnt
disc is not without modification of the console or a boot method of your own. This
project does not cover that. Starting without a loader at all (resetting the I/O
processor, carrying the drivers inside the program) is the milestone "Standing alone"
on the [roadmap](ROADMAP.md).

## What you hand out with it

The image contains more than your code: PS2SDK's start-up code and libraries are linked
into the program, and `AUDSRV.IRX` is PS2SDK's sound driver under the LGPL (a licence
with conditions for whoever passes the file on). Before you give an image to anyone
else, read "Releasing a game" in [THIRD_PARTY.md](../THIRD_PARTY.md). And make sure
everything in `assets/` is yours to distribute.

## Without a disc image

The plain `.elf` runs from a USB stick with a launcher such as wLaunchELF. It then reads
its assets from the stick's top folder, under their long names, and wants `audsrv.irx`
there as well: copy the contents of `target/assets/<game>/` and
`target/ps2/release/audsrv.irx` beside the program. This route is in the code but has
not been tried by this project's tests; see
[Assets](assets.md#how-a-game-finds-its-files).

## Related chapters

- [Assets and file names](assets.md): where a game's files go and how it finds them;
  [names on a disc](assets.md#names-on-a-disc).
- [Saves](saves.md): the memory card, and the folder the game ID names.
- [Three platforms](PLATFORMS.md): building and running for the console, a PC and the web.
- [Settings and environment variables](settings.md): every option of `./x` and every
  key of `[package.metadata.ps2]`.
- [Getting started](getting-started.md#first-run-a-playstation-2): Docker, the
  toolchain image and the network link to a console.
