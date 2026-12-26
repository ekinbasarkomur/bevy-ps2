# Disc images

Category: [Features](README.md) › Platform and tools

## What it is

A disc image is one file that holds the program, the sound driver and every asset, laid
out like a PlayStation 2 game disc. It is the way to carry a whole game to a console that
has no network link to your machine, with a loader such as Open PS2 Loader (OPL).

## Turn it on

Add `--iso` to a console build. It needs Docker, as every console build does. Give the
game its own ID in its `Cargo.toml`.

## Smallest example

```sh
./x ps2 rally --release --iso        # → target/ps2/release/rally.iso
```

```toml
[package.metadata.ps2]
id = "SLUS_990.42"
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `--iso` | off | Also makes `target/ps2/<debug or release>/<game>.iso` |
| `id` under `[package.metadata.ps2]` | `SLUS_990.10` | The name of the program on the disc, which is how loaders tell games apart. Use the same ID in `Saves::new` |
| `tools/make-iso.sh <program.elf> <assets> <out.iso> [game-id]` | | What `--iso` calls, by hand |

On the disc: `SYSTEM.CNF`, the program named after the ID, `AUDSRV.IRX`, and each asset
under a short name worked out from its path. The game's code does not change.

## Blender properties

None: this is set in code.

## Example program

None yet. Any example can be made into an image with `--iso`; no example is about it.

## Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

## Cost and limits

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

## Guide and reference

- Guide: [Disc images and OPL](../disc-images.md#what-is-on-the-disc),
  [the game ID](../disc-images.md#the-game-id),
  [names on a disc](../assets.md#names-on-a-disc)
- Reference: [Settings: the options of `./x`](../settings.md#1-the-options-of-x),
  [keys in a game's `Cargo.toml`](../settings.md#2-keys-in-a-games-cargotoml)
- Related features: [Assets by name](assets.md), [Saves](saves.md)
