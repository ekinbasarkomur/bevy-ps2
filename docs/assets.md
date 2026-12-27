# Assets and file names

A game's files live in its `assets/` folder. The build prepares them for the console,
`./x` delivers them wherever the game runs, and the game asks for them by name.

```rust
let tree  = meshes.load_obj("tree.obj")?;                    // a model
let bark  = display.load_image_asset("tree.qoi")?;           // a picture
let chime = audio.load_wav("chime.wav");                     // a sound
let level = scenes.load_level("Island", &mut display, &mut meshes)?;   // a Blender level
audio.play_music("theme.wav", true)?;                        // music, read as it plays
let text  = ps2_rt::fs::asset("notes/intro.txt")?;           // any file: its bytes
```

## What goes in, what comes out

Before every build `./x` runs `tools/assets.py`, which turns `assets/` into
`target/assets/<game>/`. Nothing is parsed on the console that can be prepared on the
development machine.

| In `assets/` | What the build makes of it | The game asks for |
|---|---|---|
| `levels/LVL_Island.glb` (also `.gltf`) | `levels/LVL_Island.scn`, plus one palette picture per texture (`LVL_Island.0.qoi`, …) | `load_level("Island", ..)` or `load("levels/LVL_Island.scn", ..)` |
| `hero.png`, `.jpg`, `.jpeg`, `.bmp` | `hero.qoi`, reduced to 255 colours so that it is stored as a palette texture (a quarter of the video memory) | `"hero.qoi"` |
| `hero.full.png` | `hero.qoi` with every colour kept (four times the video memory) | `"hero.qoi"` |
| `theme.mp3`, `.ogg`, `.flac`, `.m4a` | `theme.wav`: 16-bit mono at 24,000 samples a second, by `ffmpeg` | `"theme.wav"` |
| `lod.toml` (at the top of `assets/`) | read by the converter: the game's settings for the [automatic levels of detail](lod.md); not copied | |
| `.qoi`, `.wav`, `.obj`, and anything else | copied as it is | the same name |
| `.blend`, `.blend1`, `.py`, names starting with `.`, a `.bin` beside a `.gltf` | left out | |

Folders are kept: `assets/ui/logo.png` is `"ui/logo.qoi"`. Use `/` between parts.

The out folder is emptied first, so it always holds exactly what the game can load; a
file you delete from `assets/` is gone from the game at the next build.

Pictures can be any size up to 512x512; one whose sides are not powers of two is padded
when loaded (sprites show only the picture itself). Blender exports and their folders
are the subject of [From Blender to the PS2](BLENDER.md).

## How a game finds its files

`ps2_rt::fs::asset(name)` reads a file from the one place the game was started from:

| Started | Files are read from | How they get there |
|---|---|---|
| On a console over the network (`./x ps2 … --test/--run`) | `host:`, the development machine, over ps2link | `./x` copies the prepared files next to the program in `target/ps2/<profile>/` |
| On a console from a disc image | `cdrom0:`, the disc | `./x ps2 … --iso` puts them on the image |
| On a console from a USB stick | `mass:`, the stick's top folder | copy the contents of `target/assets/<game>/` there yourself (this route is in the code but has not been tried by this project's tests) |
| On a PC | the folder the game runs in | `./x pc … --run` and `--test` copy them there |
| On the web | handed over by the page before the game starts | `./x web` writes them beside the `.wasm` with a list, `<game>.files.json` (and `<game>.memory.json`, the game's own memory sizes, if it names any) |

Only that one place is tried: asking a device that is not there can stall a console for
seconds.

### Names on a disc

A disc's file names are short (8 characters, a dot, 3 more) and flat. So on a disc image
each file is stored under a name worked out from its path: eight hex digits of a
checksum of the lower-case path, plus up to three characters of its extension.
`tools/make-iso.sh` and `ps2_rt::fs::disc_name` work out the same name, so the game
never needs to know; you keep long names and folders. If two files ever get the same
disc name the image builder stops and says which: rename one.

Because the path is lower-cased first, `Hero.qoi` and `hero.qoi` are the same file on a
disc. Do not rely on capitals to tell files apart.

## Reading and writing files directly

`ps2_rt::fs` also reads and writes whole files by full path, with the device in front:

```rust
use ps2_rt::fs;
let bytes = fs::read("host:settings.txt")?;      // a file on the development machine
fs::write("host:dump.raw", &bytes)?;             // tests write pictures this way
let mut file = fs::File::open("host:big.dat")?;  // piece by piece: read(&mut buffer), seek(position), size()
let entries = fs::list("host:dumps")?;           // the files in a folder: name and size
fs::remove("host:dump.raw")?;                    // delete one
```

`list` and `remove` have not been run on a console yet.

`fs::open_asset(name)` opens one of the game's own files the same way, wherever the
game was started from. Reading a file piece by piece is how a level is loaded behind a
loading screen: 64 KB a frame, so that a frame can be drawn in between
(see [Levels and loading](levels.md#a-loading-screen)). Each `read` still waits for
the device.

| Path | Console | PC | Web |
|---|---|---|---|
| `host:name` | read and write, over ps2link | read and write, in the current folder | read (the game's assets only); writing goes to the browser's storage |
| `mc0:/FOLDER/name` | the memory card (use [`Saves`](saves.md) instead) | error | error |
| `mass:/name` | a USB stick | error | error |
| `cdrom0:\NAME;1` | the disc | error | error |
| `rom0:NAME` | the console's ROM | error | error |

A failed operation is a `fs::Error` holding the C library's negative code, or −1.

## Building files into the program

Small files can go into the program itself, which then needs no file at run time:

```rust
let logo = Image::from_qoi(include_bytes!("../assets/logo.qoi")).unwrap();
let hit = Sound::from_wav(include_bytes!("../assets/hit.wav")).unwrap();
```

(`Scenes::load_bytes` does the same for a converted scene file.)

Mind the [4 MiB budget](PLATFORMS.md) for the program: `./x ps2` prints the size at
every build and fails over it.

## Tools you can run by hand

| | |
|---|---|
| `tools/assets.py <assets> <out>` | What `./x` runs: prepares a whole folder |
| `tools/gltf2scene.py scene.glb [out-folder [prefix]]` | One Blender export to `.scn` and textures. `--max-size=512` allows larger textures |
| `tools/img2qoi.py picture.png [picture.qoi]` | One picture to QOI |
| `tools/build-report.py <prepared-assets> [--full]` | What `./x` prints after a build: triangles, textures and their video memory, sound, sizes, and warnings against a PS2's budgets; see [Performance](performance.md#the-build-report). The prepared assets are in `target/assets/<game>/` |
| `tools/make-iso.sh <program.elf> <assets> <out.iso> [game-id]` | A disc image; see [Disc images](disc-images.md) |

## The features of this chapter, one by one

### Assets by name

#### What it is

A game's files live in its `assets/` folder. The build prepares them for the console
(pictures to palette textures, Blender exports to scene files, music to WAV), `./x`
delivers them wherever the game runs, and the game asks for each by its name.

#### Turn it on

Put the file in the game's `assets/` folder and build with `./x`: before every build it
runs `tools/assets.py`, which turns `assets/` into `target/assets/<game>/`. There is
nothing to switch on in code.

#### Smallest example

```rust
let tree  = meshes.load_obj("tree.obj")?;                    // a model
let bark  = display.load_image_asset("tree.qoi")?;           // a picture
let chime = audio.load_wav("chime.wav");                     // a sound
let text  = ps2_rt::fs::asset("notes/intro.txt")?;           // any file: its bytes
```

#### Settings and defaults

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

#### Blender properties

- [`full-png`](2d/pictures.md#picturefullpng-file-names): the `.full.png` name keeps every colour.
- [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections): what `load_level` loads.

#### Example program

- [`assets`](#the-assets-example): a model, a picture and a sound loaded by name.
- [`oops`](troubleshooting.md#the-oops-example): reads a small text file with `ps2_rt::fs::asset`.

#### Used in

Every example in which `file:assets/` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim.md#the-aim-targets-example) | the file `examples/aim-targets/assets/levels/LVL_Range.glb` |  |
| [`assets`](#the-assets-example) | the file `examples/assets/assets/chime.wav` |  |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | the file `examples/auto-lod/assets/lod.toml` |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | the file `examples/bumps/assets/levels/LVL_Bumps.gltf` |  |
| [`climb`](climbing/climb.md#the-climb-example) | the file `examples/climb/assets/characters/CH_Climber.glb` |  |
| [`dusk`](lighting/examples.md#the-dusk-example) | the file `examples/dusk/assets/collision/COL_Yard.glb` |  |
| [`echoes`](audio.md#the-echoes-example) | the file `examples/echoes/assets/day.wav` |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | the file `examples/extras/assets/characters/CH_Lumen.glb` |  |
| [`feet`](ik.md#the-feet-example) | the file `examples/feet/assets/characters/CH_Strider.glb` |  |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | the file `examples/fullcolour/assets/gradient-reduced.png` |  |
| [`gallery`](examples/gallery.md) | the file `examples/gallery/assets/levels/LVL_Gallery.glb` |  |
| [`gleamway`](examples/gleamway.md) | the file `examples/gleamway/assets/gate.png` |  |
| [`grabs`](climbing.md#the-grabs-example) | the file `examples/grabs/assets/collision/COL_Grabs.glb` |  |
| [`hopper`](examples/hopper.md) | the file `examples/hopper/assets/characters/CH_Hopper.glb` |  |
| [`jukebox`](audio.md#the-jukebox-example) | the file `examples/jukebox/assets/drift.wav` |  |
| [`layers`](animation/layers.md#the-layers-example) | the file `examples/layers/assets/characters/CH_Layered.glb` |  |
| [`levels`](levels/example.md#the-levels-example) | the file `examples/levels/assets/characters/CH_Walker.glb` |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | the file `examples/lod-props/assets/lod.toml` |  |
| [`music`](audio.md#the-music-example) | the file `examples/music/assets/stereo.wav` |  |
| [`oops`](troubleshooting.md#the-oops-example) | the file `examples/oops/assets/oops.txt` |  |
| [`pictures`](2d/pictures.md#the-pictures-example) | the file `examples/pictures/assets/hills.qoi` |  |
| [`puppet`](animation/bones.md#the-puppet-example) | the file `examples/puppet/assets/characters/CH_Lumen.glb` |  |
| [`rally`](examples/rally.md) | the file `examples/rally/assets/characters/CH_Car.glb` |  |
| [`scene`](examples/scene.md) | the file `examples/scene/assets/characters/CH_Walker.glb` |  |
| [`surfaces`](effects.md#the-surfaces-example) | the file `examples/surfaces/assets/levels/LVL_Surfaces.glb` |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2** over the network (`examples/assets`).
  Reading from a USB stick is in the code but has not been tried by this project's tests;
  reading from a disc image waits on the image being started on a console.
- Pictures can be any size up to 512x512.
- On a disc the path is lower-cased first: `Hero.qoi` and `hero.qoi` are the same file.
- Small files can go into the program with `include_bytes!`, inside its 4 MiB budget.

#### Guide and reference

- Guide: [Assets and file names](#what-goes-in-what-comes-out),
  [how a game finds its files](#how-a-game-finds-its-files)
- Reference: [`Display`](reference.md#display), [`Meshes`](reference.md#meshes),
  [`Scenes`](reference.md#scenes), [`Audio`](reference.md#audio),
  [`Image`](reference.md#image)
- Related features: [Files on the development machine](#files-on-the-development-machine),
  [Scenes from Blender](BLENDER.md#scenes-from-blender), [Disc images](disc-images.md#disc-images)

### Files on the development machine

#### What it is

`ps2_rt::fs` reads and writes whole files by full path, with the device in front. With
`host:` a game on the console reaches the development machine over the network link:
tests write pictures of the screen this way, and a game can read a file that is not one
of its assets.

#### Turn it on

Nothing to switch on: `ps2-rt` is already a dependency of a game made with `./x new`.
On a console `host:` needs the game to have been started over ps2link
(`./x ps2 <game> --run` or `--test`).

#### Smallest example

```rust
use ps2_rt::fs;

let bytes = fs::read("host:settings.txt")?;      // a file on the development machine
fs::write("host:dump.raw", &bytes)?;             // tests write pictures this way
let mut file = fs::File::open("host:big.dat")?;  // piece by piece: read, seek, size
```

#### Settings and defaults

| Path | Console | PC | Web |
|---|---|---|---|
| `host:name` | Read and write, over ps2link | Read and write, in the current folder | Read (the game's assets only); writing goes to the browser's storage |
| `mc0:/FOLDER/name` | The memory card (use [`Saves`](saves.md#saves-1) instead) | Error | Error |
| `mass:/name` | A USB stick | Error | Error |
| `cdrom0:\NAME;1` | The disc | Error | Error |
| `rom0:NAME` | The console's ROM | Error | Error |

`fs::list(path)` gives the files in a folder (name and size), `fs::remove(path)` deletes
one, and `fs::open_asset(name)` opens one of the game's own files piece by piece.

#### Blender properties

None: this is set in code.

#### Example program

- [`files`](#the-files-example): writes 10,000 bytes to the development machine, reads
  them back and compares; a missing file is an error.

#### Used in

Every example in which `fs` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bilin`](measuring.md#the-bilin-example) | `fs` at `examples/bilin/src/lib.rs` line 765 |  |
| [`blends`](measuring.md#the-blends-example) | `fs` at `examples/blends/src/lib.rs` line 287 |  |
| [`cubes`](models.md#the-cubes-example) | `fs` at `examples/cubes/src/lib.rs` line 159 |  |
| [`dusk`](lighting/examples.md#the-dusk-example) | `fs` at `examples/dusk/src/lib.rs` line 413 |  |
| [`files`](#the-files-example) | `fs` at `examples/files/src/lib.rs` line 16 |  |
| [`fog`](effects/fog.md#the-fog-example) | `fs` at `examples/fog/src/lib.rs` line 329 |  |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | `fs` at `examples/fullcolour/src/lib.rs` line 126 |  |
| [`lantern`](lighting/examples.md#the-lantern-example) | `fs` at `examples/lantern/src/lib.rs` line 698 |  |
| [`mist`](effects/fog.md#the-mist-example) | `fs` at `examples/mist/src/lib.rs` line 497 |  |
| [`models`](models/materials.md#the-models-example) | `fs` at `examples/models/src/lib.rs` line 191 |  |
| [`oops`](troubleshooting.md#the-oops-example) | `fs` at `examples/oops/src/lib.rs` line 35 |  |
| [`pictures`](2d/pictures.md#the-pictures-example) | `fs` at `examples/pictures/src/lib.rs` line 169 |  |
| [`shades`](measuring.md#the-shades-example) | `fs` at `examples/shades/src/lib.rs` line 265 |  |
| [`sprites`](2d/pictures.md#the-sprites-example) | `fs` at `examples/sprites/src/lib.rs` line 202 |  |
| [`texels`](measuring.md#the-texels-example) | `fs` at `examples/texels/src/lib.rs` line 258 |  |
| [`triangle`](measuring.md#the-triangle-example) | `fs` at `examples/triangle/src/lib.rs` line 51 |  |

#### Cost and limits

- Console status: reading and writing `host:` files has **run on a real PlayStation 2**
  (`examples/files`). `fs::list` and `fs::remove` have not been run on a console yet.
- A game started from a disc or a USB stick has no `host:`.
- Each `read` waits for the device: the game stands still meanwhile.
- A failed operation is an `fs::Error` holding the C library's negative code, or -1.

#### Guide and reference

- Guide: [Assets: Reading and writing files directly](#reading-and-writing-files-directly)
- Reference: `ps2_rt::fs` is part of `ps2-rt`, not of the plugin: see the
  [API documentation](getting-started.md#the-api-documentation)
- Related features: [Assets by name](#assets-by-name), [Saves](saves.md#saves-1),
  [A loading screen](levels.md#a-loading-screen)

## The examples of this chapter

### The `assets` example

#### What it shows

A game's files: a model, a picture and a sound loaded by name while the program runs. The
same three calls work on every platform.

#### Picture

![The example assets on screen](images/examples/assets.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc assets --run` |
| In a browser | `./x web assets --run` |
| On a console | `./x ps2 assets --release --run` |
| Its checks | `./x pc assets --test`, `./x web assets --test`, `./x ps2 assets --release --test` |

#### Controls

None: it runs by itself.

#### What it checks

8 checks (`./x pc assets --test`); the program prints each with `ok` or `FAIL`:

- the model file loaded
- the picture file loaded
- the sound file loaded
- a missing file is an error
- the models are drawn
- leaves are textured green
- the trunk is textured brown
- sky around the trees

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 90 |
| [Assets by name](#assets-by-name) | the file `assets/chime.wav` |
| [Sound effects](audio.md#sound-effects) | `Audio` at `src/lib.rs` line 50 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 37 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 95 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 83; `Camera3d` at line 70 |
| [Materials](models/materials.md) | `.textured` at `src/lib.rs` line 83 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 108 |
- **Engine types:** [`Audio`](reference.md#audio),
  [`Camera3d`](reference.md#camera3d), [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`Mesh3d`](reference.md#mesh3d),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** 3 files in `examples/assets/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/assets/src/lib.rs`; `assets/` holds a tree as a model, its picture and a chime,
made by `make-assets.py`.

#### See also

- Guide: [Assets and file names](assets.md)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `files` example

#### What it shows

File access: it writes a file on the development machine, reads it back and compares.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc files --run` |
| In a browser | `./x web files --run` |
| On a console | `./x ps2 files --release --run` |
| Its checks | `./x pc files --test`, `./x web files --test`, `./x ps2 files --release --test` |

#### Controls

None: it prints its lines and ends.

#### What it checks

6 checks in a run on a PC (`./x pc files --test`); the program prints each with `ok` or
`FAIL`:

- write host: file
- read it back
- contents identical
- empty file round trip
- missing file is an error
- a device this machine lacks is an error

The source has 7 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Files on the development machine](#files-on-the-development-machine) | `fs` at `src/lib.rs` line 16 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 11 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/files/src/lib.rs`.

#### See also

- Guide: [Reading and writing files
  directly](#reading-and-writing-files-directly)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `launches` example

#### What it shows

A save that counts: how many times the program has been started, and how many times Cross
has been pressed in all those runs together. It is a typed save that still reads the older
layout, written by the autosave.

#### Picture

![The example launches on screen](images/examples/launches.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc launches --run` |
| In a browser | `./x web launches --run` |
| On a console | `./x ps2 launches --release --run` |
| Its checks | `./x pc launches --test`, `./x web launches --test`, `./x ps2 launches --release --test` |

#### Controls

Cross: count a press and save. Triangle: start counting from nothing again.

#### What it checks

6 checks (`./x pc launches --test`); the program prints each with `ok` or `FAIL`:

- a save's bytes turn back into what was saved
- bytes that are not a save are refused
- the first read found a save or reported none
- this launch was counted
- the save was written
- a later run finds this launch on the card

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 138 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 112 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 150 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 184; `GamepadButton` at line 196 |
| [Saves](saves.md#saves-1) | `SaveError` at `src/lib.rs` line 63; `SaveData` at line 55; `SaveWriter` at line 59; `SaveReader` at line 63 |
| [Settings that are kept](saves.md#settings-that-are-kept) | `SaveData` at `src/lib.rs` line 55 |
| [An autosave with its notice](saves.md#an-autosave-with-its-notice) | `AutosavePlugin` at `src/lib.rs` line 117; `Autosave` at line 118; `Autosaved` at line 174 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 247 |
- **Engine types:** [`Autosave`](reference.md#autosave),
  [`AutosavePlugin`](reference.md#autosaveplugin),
  [`Autosaved`](reference.md#autosaved), [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`FrameStats`](reference.md#framestats),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SaveData`](reference.md#savedata),
  [`SaveError`](reference.md#saveerror), [`SaveReader`](reference.md#savereader),
  [`SaveWriter`](reference.md#savewriter), [`Saves`](reference.md#saves),
  [`Text`](reference.md#text). Crates under them: `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2 before its latest change; not run there since.

#### Files

`examples/launches/src/lib.rs`.

#### See also

- Guide: [When the save changes: versions](saves.md#when-the-save-changes-versions)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
