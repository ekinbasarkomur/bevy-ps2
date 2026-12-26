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
(see [Levels and loading](levels.md#4-a-loading-screen)). Each `read` still waits for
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
