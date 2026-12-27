# Assets and file names

A game is a program plus its *assets*: the models, pictures, sounds, levels and other
files it shows and plays. This chapter is about how those files get from your folder
into the running game. You put a file in the game's `assets/` folder, the build prepares
it for the console, `./x` (the build script) delivers it wherever the game runs, and the
game asks for it by name.

![Five low-poly fir trees with striped brown trunks on a blue sky; a line of text reads TREE.OBJ TREE.QOI CHIME.WAV](images/examples/assets.png)
*`examples/assets`: one model file drawn five times with one picture file on it. A
third file, a chime, plays as it starts.*

```sh
./x pc assets --run       # or: ./x web assets --run, ./x ps2 assets --release --run
```

The same code runs on the console, on a PC and in a browser. Only the place the files
are read from differs, and the game never names that place.

In this chapter:

- [Assets by name](#assets-by-name): the `assets/` folder, what the build makes of each
  kind of file, where the game finds them, and files built into the program.
- [The `assets` example](#the-assets-example): a model, a picture and a sound.
- [Files on the development machine](assets/files.md#files-on-the-development-machine): reading and
  writing any file by its full path, which is how tests save pictures of the screen.
- [The `files` example](assets/files.md#the-files-example): write a file, read it back, compare.
- [The `launches` example](assets/files.md#the-launches-example): a file the game writes for itself and
  finds again at its next start, a save.
- [Tools you can run by hand](#tools-you-can-run-by-hand).

Levels and characters from Blender are assets too. How to make and export them is
[From Blender to the PS2](BLENDER.md); this chapter covers what happens to every file
after it is in `assets/`.

## Assets by name

**Why:** a console has no folder of loose files to browse. A game started over the
network reads from your machine, one started from a disc reads the disc, and a browser
has no files at all. Asking for a file *by name* and letting the engine find it means
one line of code works in all of those places.

### The smallest working code

Three files, three calls, each on the engine resource that owns that kind of thing:

From `examples/assets/src/lib.rs`, lines 53-55:

```rust
    let tree = meshes.load_obj("tree.obj");
    let bark = display.load_image_asset("tree.qoi");
    let chime = audio.load_wav("chime.wav");
```

- `meshes` is [`Meshes`](reference.md#meshes). `load_obj` reads a model in the OBJ text
  format and gives back a `MeshId`, the number the model is drawn by.
- `display` is [`Display`](reference.md#display). `load_image_asset` reads a picture in
  the QOI format (the one picture format the console reads; the build makes it from PNG
  and others) and copies it into [video memory](glossary.md#hardware) as a texture. It
  gives back a `TextureId`.
- `audio` is [`Audio`](reference.md#audio). `load_wav` reads a WAV sound and gives back
  a `SoundId`.

The name is the file's path inside `assets/`, with `/` between folders. There is no
device, no drive letter and no folder of your machine in it.

Each call reads the whole file before it returns, and the game stands still meanwhile.
So load at the start (a `Startup` system) or behind a
[loading screen](levels.md#a-loading-screen), not in the middle of play.

A file can be missing, so each call can fail. The first two return a `Result` whose
error says why; `load_wav` returns an `Option`, `None` for a missing file and for one
that is not a WAV it can read. The example keeps going either way and only draws the
trees if both files arrived:

From `examples/assets/src/lib.rs`, lines 56-58:

```rust
    if let Err(error) = &tree {
        println!("tree.obj: {error:?}");
    }
```

From `examples/assets/src/lib.rs`, lines 73-88:

```rust
    if let (Ok(tree), Ok(bark)) = (tree, bark) {
        // A small wood: the same model five times, textured.
        for (x, z, scale) in [
            // ...
        ] {
            commands.spawn((
                Mesh3d::new(tree, Color(255, 255, 255)).textured(bark),
                Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(scale)),
                Turning,
            ));
        }
    }
```

One loaded model and one loaded picture serve any number of entities: the five trees
share both.

### Levels, music and any other file

The other kinds of asset are asked for the same way, by name.

**A level or a character from Blender** is loaded by [`Scenes`](reference.md#scenes).
`load_level("Hamlet", ..)` reads `levels/LVL_Hamlet.scn` and its collision; `load` takes
the path of any one scene file:

From `examples/scene/src/lib.rs`, lines 83-84:

```rust
    let level = scenes.load_level("Hamlet", &mut display, &mut meshes);
    let walker = scenes.load("characters/CH_Walker.scn", &mut display, &mut meshes);
```

The game asks for `.scn`, the converted file, never for the `.glb` that Blender wrote.
See [Levels and loading](levels.md).

**Music** is not loaded: it is read from its file a little at a time while it plays, so
a long tune costs no memory. The call names the file and fails at once if it is not
there or not in the one format music has
([Music from a file](audio/music.md#music-from-a-file)):

From `examples/music/src/lib.rs`, lines 39-41:

```rust
    let missing = audio.play_music("nothing.wav", true);
    let stereo = audio.play_music("stereo.wav", true);
    let started = audio.play_music("tune.wav", true);
```

**Any other file** comes as its bytes from `ps2_rt::fs::asset(name)`. The `oops`
example keeps a line of text in `assets/oops.txt`:

From `examples/oops/src/lib.rs`, lines 35-36:

```rust
    let how = ps2_rt::fs::asset("oops.txt").unwrap_or_default();
    let how = core::str::from_utf8(&how).unwrap_or("").trim();
```

`asset` is what every loader above calls underneath (`Meshes::load_obj`,
`Display::load_image_asset` and `Audio::load_wav` each begin with it). Use it for a
table of numbers, a text, a format of your own.

### What goes in, what comes out

Before every build `./x` runs `tools/assets.py`, which turns `assets/` into
`target/assets/<game>/`. Nothing is parsed on the console that can be prepared on the
development machine. So the name the game asks for is the name *after* the build:

| In `assets/` | What the build makes of it | The game asks for |
|---|---|---|
| `levels/LVL_Island.glb` (also `.gltf`) | `levels/LVL_Island.scn`, plus one palette picture per texture (`LVL_Island.0.qoi`, …) | `load_level("Island", ..)` or `load("levels/LVL_Island.scn", ..)` |
| `hero.png`, `.jpg`, `.jpeg`, `.bmp` | `hero.qoi`, reduced to 255 colours so that it is stored as a palette texture (a quarter of the video memory) | `"hero.qoi"` |
| `hero.full.png` | `hero.qoi` with every colour kept (four times the video memory); see [`<picture>.full.png` file names](2d/pictures.md#picturefullpng-file-names) | `"hero.qoi"` |
| `theme.mp3`, `.ogg`, `.flac`, `.m4a` | `theme.wav`: 16-bit mono at 24,000 samples a second, by `ffmpeg` | `"theme.wav"` |
| `lod.toml` (at the top of `assets/`) | read by the converter: the game's settings for the [automatic levels of detail](lod.md); not copied | |
| `.qoi`, `.wav`, `.obj`, and anything else | copied as it is | the same name |
| `.blend`, `.blend1`, `.py`, names starting with `.`, a `.bin` beside a `.gltf` | left out | |

Folders are kept: `assets/ui/logo.png` is `"ui/logo.qoi"`. Use `/` between parts. A
folder whose name starts with `.` is left out with everything in it.

The out folder is emptied first, so it always holds exactly what the game can load; a
file you delete from `assets/` is gone from the game at the next build.

Pictures can be any size up to 512x512; one whose sides are not powers of two is padded
when loaded (sprites show only the picture itself). The build prints a line for each
file it converts, and one line of totals at the end. For `examples/assets` that line is:

```text
1 mesh, 18 triangles; 1 texture, 2 KB of video memory (880 KB free for textures in 3D);
sound 35 KB; assets 36 KB in 3 files
```

(`--report` lists the files behind it; see
[the build report](performance.md#the-build-report).)

### How a game finds its files

`ps2_rt::fs::asset(name)` reads a file from the one place the game was started from:

| Started | Files are read from | How they get there |
|---|---|---|
| On a console over the network (`./x ps2 … --test/--run`) | `host:`, the development machine, over ps2link (the small program on the console that takes a game over the network cable) | `./x` copies the prepared files next to the program in `target/ps2/<profile>/` |
| On a console from a disc image | `cdrom0:`, the disc | `./x ps2 … --iso` puts them on the image |
| On a console from a USB stick | `mass:`, the stick's top folder | copy the contents of `target/assets/<game>/` there yourself (this route is in the code but has not been tried by this project's tests) |
| On a PC | the folder the game runs in | `./x pc … --run` copies them to `target/pc/<profile>/<game>/` and starts the game there; `--test` copies them to a temporary folder |
| On the web | handed over by the page before the game starts | `./x web` writes them beside the `.wasm` with a list, `<game>.files.json` (and `<game>.memory.json`, the game's own memory sizes, if it names any) |

Only that one place is tried: asking a device that is not there can stall a console for
seconds. On a console the place is worked out from the path the program itself was
started by (`home` in `crates/ps2-rt/src/platform.rs`): `cd…` is the disc, `ma…` the
stick, anything else the development machine.

### Names on a disc

A disc's file names are short (8 characters, a dot, 3 more) and flat. So on a disc image
each file is stored under a name worked out from its path: eight hex digits of a
checksum of the lower-case path, plus up to three characters of its extension.

```text
tree.obj                 →  AFA4EB56.OBJ
levels/LVL_Island.scn    →  F20117B7.SCN
```

`tools/make-iso.sh` and `ps2_rt::fs::disc_name` work out the same name, so the game
never needs to know; you keep long names and folders. If two files ever get the same
disc name the image builder stops and says which: rename one.

Because the path is lower-cased first, `Hero.qoi` and `hero.qoi` are the same file on a
disc. Do not rely on capitals to tell files apart. See
[Disc images](disc-images.md) for the rest of what is on the disc.

### Building files into the program

Small files can go into the program itself, which then needs no file at run time. Rust's
`include_bytes!` copies a file's bytes into the program when it is compiled; the engine
then decodes them from memory instead of from a file:

From `examples/pictures/src/lib.rs`, lines 62-64:

```rust
    // The same lantern, built into the program instead of read from a file.
    let built_in = Image::from_qoi(include_bytes!("../assets/lantern.qoi"))
        .map(|image| display.load_image(&image));
```

The path in `include_bytes!` is from the source file, on your machine, at build time. It
must be a file the console can read as it is (a `.qoi`, a `.wav`): the build's
conversions do not apply here. `Sound::from_wav(bytes)` does the same for a sound and
`Scenes::load_bytes` for a converted scene file; no example uses those two this way.

Mind the [4 MiB budget](PLATFORMS.md) for the program: `./x ps2` prints the size at
every build and fails over it. A file built in is in memory for the whole game; a file
loaded by name can be unloaded with its level.

### Settings and defaults

There is nothing to switch on in code and nothing to set: a file in `assets/` is
delivered. What can be chosen is in the file's name and place:

| What | How | Default |
|---|---|---|
| Keep every colour of a picture | name it `<picture>.full.png` | reduced to 255 colours |
| A folder for a kind of asset | put the file in it and ask with the folder: `"ui/logo.qoi"` | the top of `assets/` |
| Where Blender exports go | `levels/`, `collision/`, `props/`, `characters/`, by the collection's prefix | the build prints a note for one that is elsewhere |
| Settings for automatic levels of detail | `lod.toml` at the top of `assets/` | none |
| The game's ID on a disc image | `id = "SLUS_990.42"` under `[package.metadata.ps2]` in the game's `Cargo.toml` | `SLUS_990.10` |

### Try changing

All in `examples/assets` (`./x pc assets --test`, 8 checks). The fifth and sixth rows
change `make-assets.py`, the script that writes the three files; run it again after the
edit (`python3 examples/assets/make-assets.py`). Put everything back with
`git checkout examples/assets`.

| Change | What you see | What the checks report |
|---|---|---|
| In `setup`, ask for a model that is not there: `load_obj("tree.obj")` becomes `load_obj("trees.obj")` | No trees: the blue sky and the line of text. The chime still plays. The program prints `tree.obj: File(Error(-1))` | 4 fail: "the model file loaded", "the models are drawn", "leaves are textured green", "the trunk is textured brown" |
| Ask for a picture that is not there: `load_image_asset("tree.qoi")` becomes `load_image_asset("bark.qoi")` | The same empty sky: `setup` spawns the trees only when the model *and* the picture arrived | 4 fail: "the picture file loaded", "the models are drawn" and the two colour checks |
| Ask for the sound by a name it does not have: `load_wav("chime.wav")` becomes `load_wav("chime.mp3")` | The same picture. `load_wav` gave `None`, so `setup` plays nothing | 1 fails: "the sound file loaded" |
| Take `.textured(bark)` off the `Mesh3d` | White trees, shaded by the light only (the first picture below). The picture is still loaded; nothing wears it | 2 fail: "leaves are textured green" and "the trunk is textured brown" |
| In `make-assets.py`, paint the leaves in autumn colours: `(50, 150, 70, 255) if speck else (40, 110, 55, 255)` becomes `(230, 140, 40, 255) if speck else (200, 90, 30, 255)` | Orange leaves on the same brown trunks (the second picture below). No Rust was changed: the new look came in with the file | 1 fails: "leaves are textured green" |
| In `make-assets.py`, raise the tip of the tree: `"v 0 3.0 0"` becomes `"v 0 5.0 0"` | Taller, more pointed trees: the model's tip is at 5 m instead of 3 m | All 8 checks still pass |
| Move the picture into a folder: make `assets/pictures/`, put `tree.qoi` in it, and in `setup` ask for `"pictures/tree.qoi"` | The same picture: the build keeps the folder, and the name with the folder in it finds the file | All 8 checks still pass |

![The same five trees, all white](images/assets/untextured.png)
*Without `.textured(bark)`: the model alone.*

![The same five trees with orange leaves](images/assets/autumn.png)
*With the leaf colours changed in `make-assets.py`: a new `tree.qoi`, the same program.*

### Common mistakes

- **"could not load" for a file that is in `assets/`**: the game asked for the name
  *before* the build. Ask for `hero.qoi`, not `hero.png`; for `theme.wav`, not
  `theme.mp3`; for `levels/LVL_Island.scn`, not `.glb`.
- **It loads on your PC and not in the browser or from a disc**: capitals. Many PCs
  open `Tree.obj` when asked for `tree.obj`; the web page compares names exactly (`read`
  in `crates/ps2-rt/src/fs.rs`), and a disc treats both as one file. Write every name in
  lower case, or exactly as the file is named.
- **A picture looks banded or has the wrong colours**: it had more than 255 colours and
  was reduced. Name it `<picture>.full.png` if it needs them all, and mind the video
  memory.
- **An old file is still loaded after you deleted it**: it cannot be; the out folder is
  emptied at every build. Look for a second file of the same name in another folder, or
  for a name built in with `include_bytes!`.
- **`assets: could not convert theme.mp3 (is ffmpeg installed?)`**: music in `.mp3`,
  `.ogg`, `.flac` or `.m4a` needs the `ffmpeg` program on the development machine. A
  `.wav` in the right format needs nothing.
- **The game stops for a moment in the middle of play**: something is loaded there.
  Every load waits for the device; do it at the start or behind a loading screen.
- **The game panics at the start from a disc and not over the network**: a file did not
  get onto the image, or the game reads `host:` by full path
  ([below](assets/files.md#files-on-the-development-machine)), which a disc does not have.

### Used in

Every example in which `file:assets/` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | the file `examples/aim-targets/assets/properties.json` | One level from Blender, loaded with `load_level("Range", ..)` |
| [`assets`](#the-assets-example) | the file `examples/assets/assets/chime.wav` | A model, a picture and a sound, each loaded by name |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | the file `examples/auto-lod/assets/lod.toml` | A prop, and a `lod.toml` that the converter reads and does not copy |
| [`blast`](blast/example.md#the-blast-example) | the file `examples/blast/assets/properties.json` | The list of its properties, written by the build; the yard with its barrels |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | the file `examples/bumps/assets/properties.json` | A level kept as `.gltf` text; asked for as `levels/LVL_Bumps.scn` |
| [`city`](city.md#the-city-example) | the file `examples/city/assets/properties.json` | The list of its kinds and properties; tiles, props and a character |
| [`climb`](climbing/climb.md#the-climb-example) | the file `examples/climb/assets/characters/CH_Climber.glb` | A character with its animations, from `characters/` |
| [`doors`](levels/flow.md#the-doors-example) | the file `examples/doors/assets/properties.json` | The list of its properties; its two levels |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | the file `examples/draw-distance/assets/lod.toml` | The size of the ground's pieces |
| [`dusk`](lighting/examples.md#the-dusk-example) | the file `examples/dusk/assets/collision/COL_Yard.glb` | A level and its collision, two files that `load_level("Yard", ..)` reads together |
| [`echoes`](audio/volumes-and-places.md#the-echoes-example) | the file `examples/echoes/assets/day.wav` | Two tunes read from their files as they play |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | the file `examples/extras/assets/characters/CH_Lumen.glb` | A character and two props |
| [`feet`](ik.md#the-feet-example) | the file `examples/feet/assets/characters/CH_Strider.glb` | A character with a skeleton |
| [`fields`](tiles/examples.md#the-fields-example) | the file `examples/fields/assets/collision/COL_Field_10x20.glb` | A tile's collision: one file a tile |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | the file `examples/fullcolour/assets/gradient-reduced.png` | Two PNG files: one reduced to a palette by the build, one named `.full.png` and kept whole |
| [`gallery`](examples/gallery.md) | the file `examples/gallery/assets/levels/LVL_Gallery.glb` | A level and five props |
| [`gleamway`](examples/gleamway.md) | the file `examples/gleamway/assets/gate.png` | A whole game's files: levels, props, a character, PNG pictures and music |
| [`grabs`](climbing.md#the-grabs-example) | the file `examples/grabs/assets/collision/COL_Grabs.glb` | A level and its collision |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | the file `examples/hitboxes/assets/characters/CH_Fencer.glb` | The fencer |
| [`hopper`](examples/hopper.md) | the file `examples/hopper/assets/properties.json` | A level, its collision, a character and a prop |
| [`jukebox`](audio/music.md#the-jukebox-example) | the file `examples/jukebox/assets/drift.wav` | One tune, read as it plays |
| [`layers`](animation/layers.md#the-layers-example) | the file `examples/layers/assets/characters/CH_Layered.glb` | A character with its animations |
| [`levels`](levels/example.md#the-levels-example) | the file `examples/levels/assets/characters/CH_Walker.glb` | Two levels that take turns in memory, and a character that stays |
| [`lod`](lod/examples.md#the-lod-example) | the file `examples/lod/assets/collision/COL_Lookout.glb` | The hill's collision; the tower's four versions |
| [`lod-props`](lod/examples.md#the-lod-props-example) | the file `examples/lod-props/assets/lod.toml` | A prop, and a `lod.toml` for the converter |
| [`music`](audio/music.md#the-music-example) | the file `examples/music/assets/stereo.wav` | A tune that plays, and a stereo file that music refuses |
| [`occluders`](occluders.md#the-occluders-example) | the file `examples/occluders/assets/properties.json` | The list of its properties; the street |
| [`oops`](troubleshooting.md#the-oops-example) | the file `examples/oops/assets/oops.txt` | A text file, read as bytes with `ps2_rt::fs::asset` |
| [`pictures`](2d/pictures.md#the-pictures-example) | the file `examples/pictures/assets/hills.qoi` | Three QOI pictures read by full path (`host:hills.qoi`), and one built in with `include_bytes!` |
| [`playground`](blender/playground.md#the-playground-example) | the file `examples/playground/assets/properties.json` | The list of every name the game registered, written by the build for the Blender add-on |
| [`puppet`](animation/bones.md#the-puppet-example) | the file `examples/puppet/assets/characters/CH_Lumen.glb` | A character and a level |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | the file `examples/ragdoll/assets/characters/CH_Doll.glb` | The figure that falls |
| [`rally`](examples/rally.md) | the file `examples/rally/assets/characters/CH_Car.glb` | A circuit, its collision, a car and four props |
| [`reactions`](hits/reactions.md#the-reactions-example) | the file `examples/reactions/assets/characters/CH_Walker.glb` | The walker |
| [`rope`](rope.md#the-rope-example) | the file `examples/rope/assets/properties.json` | The list of its properties; the level with the bell rope |
| [`scene`](examples/scene.md) | the file `examples/scene/assets/characters/CH_Walker.glb` | A level, its collision, a character and two props: the layout a new game starts from |
| [`states`](animation/states.md#the-states-example) | the file `examples/states/assets/characters/CH_States.glb` | The figure and its animations |
| [`streaming`](tiles/examples.md#the-streaming-example) | the file `examples/streaming/assets/collision/COL_Meadow.glb` | The meadow's collision; its props |
| [`surfaces`](effects.md#the-surfaces-example) | the file `examples/surfaces/assets/levels/LVL_Surfaces.glb` | One level |
| [`thicket`](rules/thicket.md#the-thicket-example) | the file `examples/thicket/assets/properties.json` | What its kinds and the library's properties say of themselves, written by `./x properties` for the Blender add-on |
| [`workflow`](workflow/example.md#the-workflow-example) | the file `examples/workflow/assets/properties.json` | The list of its kinds and fields, written by the build |

A game made with `./x new` starts with a copy of `scene`'s `assets/` and `art/`.

### What it costs

- Console status: **run on a real PlayStation 2** over the network (`examples/assets`).
  Reading from a USB stick is in the code but has not been tried by this project's
  tests; reading from a disc image waits on an image being started on a console
  ([Disc images](disc-images.md)).
- Every load reads the whole file and the game waits for it. How long a file takes from
  a disc has not been measured.
- Pictures can be any size up to 512x512. A picture reduced to a palette takes a quarter
  of the video memory of the same picture with every colour.
- A name is at most 255 bytes with its device (`MAX_PATH` in `crates/ps2-rt/src/fs.rs`).
- A game without an `assets/` folder is built and delivered the same way, with nothing
  to copy.

## The `assets` example

### What it shows

A game's files: a model, a picture and a sound loaded by name while the program runs.
The same three calls work on every platform. You see five fir trees, all the same model
with the same picture on it, and hear a two-note chime once at the start. After the
checks the trees turn slowly.

![Five low-poly fir trees with striped brown trunks on a blue sky](images/examples/assets.png)
*`assets` as it is: `tree.obj` five times, `tree.qoi` on each.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc assets --run` |
| In a browser | `./x web assets --run` |
| On a console | `./x ps2 assets --release --run` |
| Its checks | `./x pc assets --test`, `./x web assets --test`, `./x ps2 assets --release --test` |

`./x ps2 assets --release --iso` builds a disc image with the three files on it.

### Controls

None: it runs by itself.

### Its assets

Three files in `examples/assets/assets/`, all written by `examples/assets/make-assets.py`
from numbers in the script, so that no modelling or sound program is needed:

| File | Size | What it is | Made by |
|---|---|---|---|
| `tree.obj` | 575 bytes | A fir tree of 18 triangles: a square trunk and a six-sided cone, with texture coordinates | `tree_obj()` |
| `tree.qoi` | 798 bytes | A 32x32 picture: brown bark stripes on the left half, green leaf speckles on the right | `bark_and_leaves()` |
| `chime.wav` | 35,324 bytes | Two notes that fade out, 0.8 seconds, 16-bit mono at 22,050 samples a second | `chime_wav()` |

All three are formats the console reads, so the build copies them as they are. The
model's texture coordinates choose a half of the picture for each part:

From `examples/assets/make-assets.py`, lines 29-30:

```python
    # Texture coordinates: the left half of the picture is bark, the right half leaves.
    lines += ["vt 0.05 0.0", "vt 0.45 0.0", "vt 0.45 1.0", "vt 0.05 1.0", "vt 0.55 0.0", "vt 0.95 0.0", "vt 0.75 1.0"]
```

The chime's rate is not the mixer's on purpose: the loader converts it.

To change a file, change the script and run it again:

```sh
python3 examples/assets/make-assets.py     # prints each file and its size
./x pc assets --run
```

### A tour of the source

One file, `examples/assets/src/lib.rs`, 141 lines.

**The `App`.** `setup` runs once and loads everything; `turn` runs every frame; `checks`
is in `First`, the earliest schedule of a frame, so it looks at the picture the frame
before left on the screen.

From `examples/assets/src/lib.rs`, lines 36-43:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .init_resource::<Loaded>()
        .add_systems(Startup, setup)
        .add_systems(Update, turn)
        .add_systems(First, checks)
        .run();
```

**`setup`** makes the three calls [shown above](#the-smallest-working-code), then notes
in a resource of its own how each went. It also asks for a file that does not exist,
because a loader that never fails cannot be told from one that never looks:

From `examples/assets/src/lib.rs`, lines 59-67:

```rust
    *loaded = Loaded {
        model: tree.is_ok(),
        picture: bark.is_ok(),
        sound: chime.is_some(),
        missing_is_error: meshes.load_obj("nothere.obj").is_err(),
    };
    if let Some(chime) = chime {
        audio.play(chime, 255);
    }
```

`audio.play(chime, 255)` plays the sound once at full volume
([Sound effects](audio.md#sound-effects)). Then come the camera, the five trees
([quoted above](#the-smallest-working-code)) and a line of
[text](2d/text.md) with the three file names.

**`turn`** turns each tree a little every frame, but only after the checks have looked,
so that the picture they look at is the same in every run:

From `examples/assets/src/lib.rs`, lines 95-102:

```rust
fn turn(stats: Res<FrameStats>, mut trees: Query<&mut Transform, With<Turning>>) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    for mut transform in &mut trees {
        transform.rotate_y(0.01);
    }
}
```

**`checks`** runs at frame 20. It reports what `setup` noted, then reads pixels back
from the screen to see that the picture really is on the model:

From `examples/assets/src/lib.rs`, lines 123-131:

```rust
    // The middle tree: leaves (green) above the centre, trunk (brown) below it.
    let green =
        |p: u32| channels(p)[1] > channels(p)[0] + 15 && channels(p)[1] > channels(p)[2] + 15;
    let brown =
        |p: u32| channels(p)[0] > channels(p)[1] + 10 && channels(p)[1] > channels(p)[2] + 10;
    t.check(
        "leaves are textured green",
        green(at(0, 60)) || green(at(4, 50)),
    );
```

The tests "greener than red and blue" and "red over green over blue" pass for the
colours of the picture and fail for a white, untextured tree. Nothing plays by itself
here; the program is the same with and without `--test`.

### What it checks

8 checks (`./x pc assets --test`); the program prints each with `ok` or `FAIL`:

- the model file loaded
- the picture file loaded
- the sound file loaded
- a missing file is an error
- the models are drawn
- leaves are textured green
- the trunk is textured brown
- sky around the trees

What they prove:

- The first three prove that **each kind of file arrives by name** on the platform the
  test runs on: from a temporary folder on a PC, from the page on the web, over the
  network on a console.
- "A missing file is an error" proves that a wrong name is reported and not a crash.
- "The models are drawn" (more than 20 triangles; five trees are 90) and the two colour
  checks prove that the file's *content* arrived whole: the model has its shape and its
  texture coordinates, and the picture has its colours in the right halves.
- "Sky around the trees" proves that nothing else was drawn over the picture.

### Ideas to change

The edits to the three loads and to the asset script are under
[Try changing](#try-changing). A few more in `examples/assets/src/lib.rs`:

| Change | What happens |
|---|---|
| In `setup`, `meshes.load_obj("nothere.obj")` becomes `meshes.load_obj("tree.obj")` | The picture is the same. The file exists, so asking for it is no error, and the check that a wrong name is noticed has nothing to notice. 1 fails: "a missing file is an error" |
| `audio.play(chime, 255);` becomes `audio.play(chime, 60);` | The chime is quiet. All 8 checks still pass: none listens (from the code of `checks`, not from a run) |
| `transform.rotate_y(0.01);` becomes `transform.rotate_y(0.1);` | After frame 20 the trees spin ten times as fast. All 8 checks still pass: `turn` does nothing until the checks have run (from the code of `turn`, not from a run) |
| `const CHECK_FRAME: u32 = 20;` becomes `2` | The checks look at the second frame. They read the picture the frame before left, and the first frame already drew the trees (the program prints `frame 2: 90 triangles`). All 8 checks still pass: loading in `Startup` is done before anything is drawn |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 90 |
| [Assets by name](#assets-by-name) | the file `assets/chime.wav` |
| [Sound effects](audio.md#sound-effects) | `Audio` at `src/lib.rs` line 50 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 37 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 95 |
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

### Console status

Passed on a real PlayStation 2, started over the network. Its disc image has not been
started on a console.

### Files

`examples/assets/src/lib.rs`; `assets/` holds a tree as a model, its picture and a chime,
made by `make-assets.py`. [The examples' gallery](gallery.md) runs it in a web page, with
its code beside it.

## Tools you can run by hand

`./x` runs these for you at every build. Each can also be run alone, to see what it
makes of one file:

| | |
|---|---|
| `tools/assets.py <assets> <out>` | What `./x` runs: prepares a whole folder |
| `tools/gltf2scene.py scene.glb [out-folder [prefix]]` | One Blender export to `.scn` and textures. `--max-size=512` allows larger textures |
| `tools/img2qoi.py picture.png [picture.qoi]` | One picture to QOI |
| `tools/build-report.py <prepared-assets> [--full]` | What `./x` prints after a build: triangles, textures and their video memory, sound, sizes, and warnings against a PS2's budgets; see [Performance](performance.md#the-build-report). The prepared assets are in `target/assets/<game>/` |
| `tools/make-iso.sh <program.elf> <assets> <out.iso> [game-id]` | A disc image; see [Disc images](disc-images.md) |

## Related chapters

- [From Blender to the PS2](BLENDER.md): making the levels, props and characters that
  go into `assets/`.
- [Levels and loading](levels.md): loading a level behind a loading screen and
  unloading it again.
- [Pictures](2d/pictures.md): picture files, palettes and `<picture>.full.png`.
- [Sound and music](audio.md): sounds from files and music read as it plays.
- [Saves](saves.md): what a game keeps between runs.
- [Disc images](disc-images.md): a whole game in one file for a console without a
  network link.
- [Performance](performance.md#the-build-report): the build's report on what the assets
  take.
- [Reference](reference.md#display): `Display`, `Meshes`, `Scenes`, `Audio`.
