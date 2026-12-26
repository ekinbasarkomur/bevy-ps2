# Files on the development machine

Category: [Features](README.md) › Saving and files

## What it is

`ps2_rt::fs` reads and writes whole files by full path, with the device in front. With
`host:` a game on the console reaches the development machine over the network link:
tests write pictures of the screen this way, and a game can read a file that is not one
of its assets.

## Turn it on

Nothing to switch on: `ps2-rt` is already a dependency of a game made with `./x new`.
On a console `host:` needs the game to have been started over ps2link
(`./x ps2 <game> --run` or `--test`).

## Smallest example

```rust
use ps2_rt::fs;

let bytes = fs::read("host:settings.txt")?;      // a file on the development machine
fs::write("host:dump.raw", &bytes)?;             // tests write pictures this way
let mut file = fs::File::open("host:big.dat")?;  // piece by piece: read, seek, size
```

## Settings and defaults

| Path | Console | PC | Web |
|---|---|---|---|
| `host:name` | Read and write, over ps2link | Read and write, in the current folder | Read (the game's assets only); writing goes to the browser's storage |
| `mc0:/FOLDER/name` | The memory card (use [`Saves`](saves.md) instead) | Error | Error |
| `mass:/name` | A USB stick | Error | Error |
| `cdrom0:\NAME;1` | The disc | Error | Error |
| `rom0:NAME` | The console's ROM | Error | Error |

`fs::list(path)` gives the files in a folder (name and size), `fs::remove(path)` deletes
one, and `fs::open_asset(name)` opens one of the game's own files piece by piece.

## Blender properties

None: this is set in code.

## Example program

- [`files`](../examples/files.md): writes 10,000 bytes to the development machine, reads
  them back and compares; a missing file is an error.

## Used in

Every example in which `fs` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bilin`](../examples/bilin.md) | `fs` at `examples/bilin/src/lib.rs` line 765 |  |
| [`blends`](../examples/blends.md) | `fs` at `examples/blends/src/lib.rs` line 287 |  |
| [`cubes`](../examples/cubes.md) | `fs` at `examples/cubes/src/lib.rs` line 159 |  |
| [`dusk`](../examples/dusk.md) | `fs` at `examples/dusk/src/lib.rs` line 413 |  |
| [`files`](../examples/files.md) | `fs` at `examples/files/src/lib.rs` line 16 |  |
| [`fog`](../examples/fog.md) | `fs` at `examples/fog/src/lib.rs` line 329 |  |
| [`lantern`](../examples/lantern.md) | `fs` at `examples/lantern/src/lib.rs` line 698 |  |
| [`mist`](../examples/mist.md) | `fs` at `examples/mist/src/lib.rs` line 497 |  |
| [`models`](../examples/models.md) | `fs` at `examples/models/src/lib.rs` line 191 |  |
| [`oops`](../examples/oops.md) | `fs` at `examples/oops/src/lib.rs` line 35 |  |
| [`pictures`](../examples/pictures.md) | `fs` at `examples/pictures/src/lib.rs` line 169 |  |
| [`shades`](../examples/shades.md) | `fs` at `examples/shades/src/lib.rs` line 265 |  |
| [`sprites`](../examples/sprites.md) | `fs` at `examples/sprites/src/lib.rs` line 202 |  |
| [`texels`](../examples/texels.md) | `fs` at `examples/texels/src/lib.rs` line 258 |  |
| [`triangle`](../examples/triangle.md) | `fs` at `examples/triangle/src/lib.rs` line 51 |  |

## Cost and limits

- Console status: reading and writing `host:` files has **run on a real PlayStation 2**
  (`examples/files`). `fs::list` and `fs::remove` have not been run on a console yet.
- A game started from a disc or a USB stick has no `host:`.
- Each `read` waits for the device: the game stands still meanwhile.
- A failed operation is an `fs::Error` holding the C library's negative code, or -1.

## Guide and reference

- Guide: [Assets: Reading and writing files directly](../assets.md#reading-and-writing-files-directly)
- Reference: `ps2_rt::fs` is part of `ps2-rt`, not of the plugin: see the
  [API documentation](../getting-started.md#the-api-documentation)
- Related features: [Assets by name](assets.md), [Saves](saves.md),
  [A loading screen](loading-screens.md)
