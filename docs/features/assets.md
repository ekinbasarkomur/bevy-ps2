# Assets by name

Category: [Features](README.md) › Saving and files

## What it is

A game's files live in its `assets/` folder. The build prepares them for the console
(pictures to palette textures, Blender exports to scene files, music to WAV), `./x`
delivers them wherever the game runs, and the game asks for each by its name.

## Turn it on

Put the file in the game's `assets/` folder and build with `./x`: before every build it
runs `tools/assets.py`, which turns `assets/` into `target/assets/<game>/`. There is
nothing to switch on in code.

## Smallest example

```rust
let tree  = meshes.load_obj("tree.obj")?;                    // a model
let bark  = display.load_image_asset("tree.qoi")?;           // a picture
let chime = audio.load_wav("chime.wav");                     // a sound
let text  = ps2_rt::fs::asset("notes/intro.txt")?;           // any file: its bytes
```

## Settings and defaults

| In `assets/` | The game asks for |
|---|---|
| `hero.png`, `.jpg`, `.jpeg`, `.bmp` | `"hero.qoi"`, reduced to 255 colours: a palette texture |
| `hero.full.png` | `"hero.qoi"` with every colour kept (four times the video memory) |
| `theme.mp3`, `.ogg`, `.flac`, `.m4a` | `"theme.wav"`: 16-bit mono at 24,000 samples a second, by `ffmpeg` |
| `levels/LVL_Island.glb` | `load_level("Island", ..)` |
| `.qoi`, `.wav`, `.obj` and anything else | The same name, copied as it is |
| `ui/logo.png` | `"ui/logo.qoi"`: folders are kept, with `/` between parts |

Where the files are read from depends on how the game was started: the development
machine over the network, the disc, a USB stick, the run folder on a PC, the page on the
web. Only that one place is tried.

## Blender properties

- [`full-png`](../properties/full-png.md): the `.full.png` name keeps every colour.
- [`LVL_<Name>` collections](../properties/LVL.md): what `load_level` loads.

## Example program

- [`assets`](../examples/assets.md): a model, a picture and a sound loaded by name.
- [`oops`](../examples/oops.md): reads a small text file with `ps2_rt::fs::asset`.

## Cost and limits

- Console status: **run on a real PlayStation 2** over the network (`examples/assets`).
  Reading from a USB stick is in the code but has not been tried by this project's tests;
  reading from a disc image waits on the image being started on a console.
- Pictures can be any size up to 512x512.
- On a disc the path is lower-cased first: `Hero.qoi` and `hero.qoi` are the same file.
- Small files can go into the program with `include_bytes!`, inside its 4 MiB budget.

## Guide and reference

- Guide: [Assets and file names](../assets.md#what-goes-in-what-comes-out),
  [how a game finds its files](../assets.md#how-a-game-finds-its-files)
- Reference: [`Display`](../reference.md#display), [`Meshes`](../reference.md#meshes),
  [`Scenes`](../reference.md#scenes), [`Audio`](../reference.md#audio),
  [`Image`](../reference.md#image)
- Related features: [Files on the development machine](host-files.md),
  [Scenes from Blender](scenes-from-blender.md), [Disc images](disc-images.md)
