# Disc images and OPL

A disc image is one file that holds the program, the sound driver and every asset, laid
out like a PlayStation 2 game disc. It is the way to carry a whole game to a console
that has no network link to your machine.

```sh
./x ps2 rally --release --iso        # → target/ps2/release/rally.iso
```

> **Status.** The image builder exists and its layout is the standard one, but starting
> an image on a console has **not been verified by this project yet** (see "Known
> limits" in the [roadmap](ROADMAP.md)). The examples are tested on a console over the
> network link instead. If you try an image, please report what happened.

## What is on the disc

| File on the disc | What it is |
|---|---|
| `SYSTEM.CNF` | Three lines that tell the console which program to start (`BOOT2 = cdrom0:\SLUS_990.10;1`), a version, and the video mode (`PAL`) |
| `SLUS_990.10` | The program (the `.elf`), named after the game's ID |
| `AUDSRV.IRX` | The sound driver, from PS2SDK, unchanged |
| `1A2B3C4D.SCN`, `…QOI`, `…WAV` | The game's assets, each under a short name worked out from its path (see [Assets](assets.md#names-on-a-disc)) |

A game started from a disc reads its assets from the disc, because the loader starts it
with a `cdrom0:` path; nothing in the game's code changes.

## The game ID

Every PlayStation 2 game has an ID of the form `SLUS_990.10`; the program on the disc is
named after it, and so is the folder of its saves on a memory card. To give your game its own, say so in
its `Cargo.toml`:

```toml
[package.metadata.ps2]
id = "SLUS_990.42"
```

`./x … --iso` names the program on the disc after it (without it, `SLUS_990.10`),
and use the same ID in the game's code if it saves: `Saves::new("SLUS_990.42", "My Game")`.
Homebrew made with this project uses the range `SLUS_990.xx`.

`SYSTEM.CNF` says `VMODE = PAL`. The engine itself sets the video mode from the
console's region when the game starts, whatever that line says.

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

The image is an ordinary ISO 9660 file system and can be written to a disc, but a
console only starts discs it accepts, which a burnt disc is not without modification of
the console or a boot method of your own. This project does not cover that. Starting
without a loader at all (resetting the I/O processor, carrying the drivers inside the
program) is milestone M23 on the [roadmap](ROADMAP.md).

## What you hand out with it

The image contains more than your code: PS2SDK's start-up code and libraries are linked
into the program, and `AUDSRV.IRX` is PS2SDK's sound driver under the LGPL. Before you
give an image to anyone else, read "Releasing a game" in
[THIRD_PARTY.md](../THIRD_PARTY.md). And make sure everything in `assets/` is yours to
distribute.

## Without a disc image

The plain `.elf` runs from a USB stick with a launcher such as wLaunchELF. It then reads
its assets from the stick's top folder and wants `audsrv.irx` there as well. See
[Assets](assets.md#how-a-game-finds-its-files).

## The features of this chapter, one by one

### Disc images

#### What it is

A disc image is one file that holds the program, the sound driver and every asset, laid
out like a PlayStation 2 game disc. It is the way to carry a whole game to a console that
has no network link to your machine, with a loader such as Open PS2 Loader (OPL).

#### Turn it on

Add `--iso` to a console build. It needs Docker, as every console build does. Give the
game its own ID in its `Cargo.toml`.

#### Smallest example

```sh
./x ps2 rally --release --iso        # → target/ps2/release/rally.iso
```

```toml
[package.metadata.ps2]
id = "SLUS_990.42"
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `--iso` | off | Also makes `target/ps2/<debug or release>/<game>.iso` |
| `id` under `[package.metadata.ps2]` | `SLUS_990.10` | The name of the program on the disc, which is how loaders tell games apart. Use the same ID in `Saves::new` |
| `tools/make-iso.sh <program.elf> <assets> <out.iso> [game-id]` | | What `--iso` calls, by hand |

On the disc: `SYSTEM.CNF`, the program named after the ID, `AUDSRV.IRX`, and each asset
under a short name worked out from its path. The game's code does not change.

#### Blender properties

None: this is set in code.

#### Example program

None yet. Any example can be made into an image with `--iso`; no example is about it.

#### Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

#### Cost and limits

- Console status: **built for the console, not run on one yet**, by the guide and the
  roadmap: starting an image on a console has not been verified by this project. The
  README's feature table notes that the 0.8.0 image of Pebble Rally was played from OPL,
  and that newer images are built but not yet tried.
- A disc's file names are 8 characters, a dot and 3 more. If two assets get the same
  disc name the image builder stops and says which: rename one.
- A burnt disc is not started by a console without modification; this project does not
  cover that. Starting without a loader is on the roadmap.
- The image contains PS2SDK's code and its sound driver: read "Releasing a game" in the
  third-party licences before you hand one out.
- Without an image, the plain `.elf` runs from a USB stick with a launcher.

#### Guide and reference

- Guide: [Disc images and OPL](#what-is-on-the-disc),
  [the game ID](#the-game-id),
  [names on a disc](assets.md#names-on-a-disc)
- Reference: [Settings: the options of `./x`](settings.md#1-the-options-of-x),
  [keys in a game's `Cargo.toml`](settings.md#2-keys-in-a-games-cargotoml)
- Related features: [Assets by name](assets.md#assets-by-name), [Saves](saves.md#saves-1)
