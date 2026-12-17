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
named after it, and so is the folder of its saves on a memory card. `./x … --iso` uses
`SLUS_990.10` for every game. To give yours its own, run the image builder yourself
after a build:

```sh
./x ps2 mygame --release
tools/make-iso.sh target/ps2/release/mygame.elf target/assets/mygame mygame.iso SLUS_990.42
```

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
