# Settings and environment variables

Every switch of the build and of a running game, in one place: the options of `./x`,
the keys a game's `Cargo.toml` can hold, the environment variables, the options in a
web page's address, the cargo features, and the options of the tools. Each row links to
the guide that explains it with an example.

Nothing here is needed for a first game: `./x pc <game> --run` works with none of it.

## Contents

1. [The options of `./x`](#1-the-options-of-x)
2. [Keys in a game's `Cargo.toml`](#2-keys-in-a-games-cargotoml)
3. [Environment variables](#3-environment-variables)
4. [Options in a web page's address](#4-options-in-a-web-pages-address)
5. [Cargo features](#5-cargo-features)
6. [Settings files](#6-settings-files)
7. [Options of the tools](#7-options-of-the-tools)
8. [Which wins](#8-which-wins)

## 1. The options of `./x`

`./x` is the one build command. Its shape is
`./x <ps2|pc|web> <game> [options]`; `<game>` is a folder in `games/` or `examples/`,
or the path of a game [in a folder of its own](own-repository.md).

`./x props <game>` is the one other shape: it writes the game's
`assets/properties.json`, the list of its kinds and properties for the Blender add-on
and the converter's checks, and builds nothing else. Every ordinary build does the same
first when the game's registrations changed ([The list file](workflow/checks.md#the-list-file)).

| Option | Platforms | Default | What it does | Guide |
|---|---|---|---|---|
| (none) | all | | Builds a debug program: overflow checks and debug assertions stay in | [Getting started](getting-started.md) |
| `--release` | all | off | Builds the release program: smaller and faster, without those checks. A console wants this one | [Getting started](getting-started.md) |
| `--run` | all | off | Builds, then runs: a window on a PC (keyboard, sound; Esc closes it), a page served on `http://localhost:8000/` for the web, the program started on the console | [Getting started](getting-started.md) |
| `--test` | all | off | Builds, runs the game's own checks, and exits with their result (0 is a pass) | [Testing a game](testing.md#running-tests) |
| `--iso` | ps2 | off | Also makes a disc image, `target/ps2/<debug or release>/<game>.iso` | [Disc images](disc-images.md) |
| `--report` | all | off | Lists the meshes, textures, sounds and sizes against a PS2's budgets, instead of the one line every build prints | [Performance](performance.md#the-build-report) |
| `--no-props` | all | off | Skips the step that writes `assets/properties.json` before the build | [The list file](workflow/checks.md#the-list-file) |
| `--features=<list>` | all | none | Cargo features for this build, separated by commas: `--features=bevy_ps2/frame-log` | [Cargo features](#5-cargo-features) |
| `--opt=<setting>` | ps2, with `--release` | `default` | The compiler setting: `default`, `size`, `size-one-unit`, `size-fast-frame`, `size-fast-engine`, or `all` for every one in turn with a table of sizes | [Build settings](build-settings.md) |

`--run`, `--test` and `--iso` exclude each other: the last one given is used.

Other forms of the command:

| Command | What it does | Guide |
|---|---|---|
| `./x new <name>` | Starts a game in `games/<name>/` from the template. The name is 1 to 8 of `a-z`, `0-9`, `-`, `_`, starting with a lower-case letter | [Your first game](first-game.md) |
| `./x new <path>` | Starts a game in a folder of its own, anywhere (a path has a `/` in it) | [A game in its own repository](own-repository.md) |
| `./x gallery [names] [--run] [--no-build] [--port=<n>]` | Builds every example (or the ones named) for the web and writes one site into `target/gallery/` | [The examples' gallery](gallery.md) |
| `./x gallery --docs [--run]` | Only this book as web pages, in about a second | [The examples' gallery](gallery.md#the-book-on-the-site) |

## 2. Keys in a game's `Cargo.toml`

A game can keep a few settings of its own under one heading of its `Cargo.toml`. All
are optional.

```toml
[package.metadata.ps2]
id = "SLUS_990.42"     # the game's ID on a disc image
test_frames = 6000     # the web test gives up after this many frames
ram_mb = 64            # PC and web only: more memory than a PS2 has
vram_mb = 8            # PC and web only: more video memory than a PS2 has
unknown_kind = "warn"  # an object whose `Kind` the game does not have is a warning, not the end of the build
```

| Key | Value | Default | What it does | Guide |
|---|---|---|---|---|
| `id` | text, in the form `SLUS_990.42` | `SLUS_990.10` | The name of the program on a disc image, which is how loaders tell games apart | [Disc images](disc-images.md#the-game-id) |
| `test_frames` | whole number | 3000 | How many frames `./x web <game> --test` runs before it calls the test a hang. For a game whose self-test plays for longer than a minute | [Testing](testing.md#a-longer-self-test-on-the-web) |
| `ram_mb` | whole number, 32 to 1024 | 32 | On a PC and the web the game starts with this much memory. The console has 32 MB whatever this says | [Three platforms](PLATFORMS.md#a-games-own-sizes) |
| `vram_mb` | whole number, 4 to 64 | 4 | The same for video memory. The console has 4 MB whatever this says | [Three platforms](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments) |

A game that sets `ram_mb` or `vram_mb` no longer proves that it fits a console: the
program says so in a line when it starts.

The package's `description` is also used: it is the example's one line in the gallery.

## 3. Environment variables

Set one in front of the command: `PS2_REGION=ntsc ./x pc display --test`.

### For the build and the tools

| Variable | Value | Default | What it does | Guide |
|---|---|---|---|---|
| `PS2HOSTNAME` | an IP address | none (needed) | The console's address, for `./x ps2 … --test` and `--run` | [Getting started](getting-started.md) |
| `PS2_PROPS` | a file's path | not set | Read by a game built with the `describe` feature, on a PC: it writes its kinds and properties to that file as JSON and ends without running. `./x props` and every build set it for the list step; nobody sets it by hand | [The list file](workflow/checks.md#the-list-file) |
| `PS2DEV_IMAGE` | a Docker image's name | `ps2dev-local` | The image with the PS2 toolchain, used by `./x ps2` and `--iso` | [Getting started](getting-started.md) |
| `BEVY_PS2_HOME` | a folder | the tag named in the game's `Cargo.toml`, fetched | For a game in its own repository: the engine checkout its `./x` uses | [A game in its own repository](own-repository.md#how-the-game-finds-the-engine) |
| `PS2_TEST_FRAMES` | whole number | `test_frames`, else 3000 | The web test's frame limit for one run | [Testing](testing.md#a-longer-self-test-on-the-web) |
| `PS2_FRAME_LOG` | `FROM..TO`, two frame numbers | `100..700` | Read when the game is **built** with the `frame-log` feature: the frames whose timing counters are summed | [Performance](performance.md#measuring-a-whole-run) |

### For a game running on a PC

These are read by the PC program when it starts. A console build ignores all of them;
a web page has [its own](#4-options-in-a-web-pages-address).

| Variable | Value | Default | What it does | Guide |
|---|---|---|---|---|
| `PS2_REGION` | `ntsc` | PAL | A 640x448 picture at 60 Hz instead of PAL's 640x512 at 50 Hz. It only decides when the game leaves the choice open | [Display options](display.md#pal-or-ntsc) |
| `PS2_CLOCK` | `frame` or `real` | what the game asked for | `frame`: the game's time steps exactly one TV frame per update, so a run repeats to the bit. `real`: the time that really passed | [Display options](display.md#a-clock-that-steps-one-tv-frame) |
| `PS2_ASPECT` | `wide` or `standard` | what the game asked for | Draws the picture for a 16:9 TV (the window takes that shape), or for 4:3 | [Display options](display.md#a-wide-screen) |
| `PS2_RAM_MB` | whole number, 32 to 1024 | 32, or the game's `ram_mb` | Pretends the machine has more memory than a PS2 | [Three platforms](PLATFORMS.md#a-games-own-sizes) |
| `PS2_VRAM_MB` | whole number, 4 to 64 | 4, or the game's `vram_mb` | Pretends it has more video memory than a PS2 | [Three platforms](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments) |
| `PS2_FAST` | anything, usually `1` | not set | Does not wait for real time between frames. The game's own clock still ticks once a frame. `--test` sets it | [Testing](testing.md#running-tests) |
| `PS2_DUMP` | a file name ending in `.ppm` | not set | Writes each frame's picture to that file; the last frame stays | [Three platforms](PLATFORMS.md#seeing-the-picture) |
| `PS2_DUMP_FRAME` | a frame number | every frame | With `PS2_DUMP`: only that frame is written | [Three platforms](PLATFORMS.md#seeing-the-picture) |
| `PS2_AUDIO_DUMP` | a file name ending in `.wav` | not set | Writes the game's sound to that file, with or without a window | [Sound and music](audio.md) |
| `PS2_PACE` | a file name | not set | Writes a line for every frame when the program ends: how long it took, and what with | [Three platforms](PLATFORMS.md#does-it-run-evenly) |
| `PS2_WINDOW_FRAMES` | a number of frames | not set | With `--run`: closes the window after that many frames | [Getting started](getting-started.md#environment-variables) |
| `PS2_SELF_PLAY` | `1` | not set | With `--run`: the game plays by itself, as its test does. The window sets it when you press F1 | [Input](input/more.md#games-that-play-by-themselves) |

`PS2_CLOCK`, `PS2_ASPECT` and `PS2_VRAM_MB` say so in one line when their value is not
one they understand, and ignore it. `PS2_CLOCK` and `PS2_ASPECT` win over what the game
asked for.

## 4. Options in a web page's address

The page that `./x web <game> --run` serves reads these from its address:
`http://localhost:8000/?game=quads&vram=8`.

| Option | Value | Default | What it does |
|---|---|---|---|
| `game` | a game's name | `quads` | Which program of the folder to start |
| `ram` | megabytes | 32, or the game's `ram_mb` | The same as `PS2_RAM_MB` on a PC |
| `vram` | megabytes, 4 to 64 | 4, or the game's `vram_mb` | The same as `PS2_VRAM_MB` on a PC |

The TV standard, the clock and the picture's shape have no option in the address: a
web build uses what the game asked for (see [Display options](display.md)).

## 5. Cargo features

All of them belong to the `bevy_ps2` crate, and all are off unless asked for. The other
crates of the engine (`ps2-rt`, `ps2-gs`, `ps2-pad`, `ps2-audio`, `ps2-image`,
`ps2-softgs`, `ps2-sys`) have no features.

| Feature | What it adds | What it costs | How to switch it on | Guide |
|---|---|---|---|---|
| `window` | The PC build in a window, with the keyboard as the controller and sound from the speakers | Nothing on a console or the web: its code is for PC builds only | `./x pc <game> --run` switches it on for you. Tests run without it | [Getting started](getting-started.md) |
| `debug` | The debugging tools (`DebugPlugin`): lines and labels over the picture, the frame time overlay, a fly camera, pause and single frames | Code in the program, and time each frame while they draw. A game that does not ask has none of it compiled in | A feature of your own that names it, so a release leaves it out: see the guide | [Debugging](debugging.md#6-keep-it-out-of-a-release) |
| `describe` | For the tools, not for games: the descriptions of fields and kinds (`about`, `range`, `group`, `KindInfo`) and the code that writes them out when `PS2_PROPS` is set | Nothing in a game: only the list step builds with it, on a PC, in `target/describe/` | `./x props <game>`, and every `./x` build of a game that registers kinds or properties, switch it on for that step | [The list file](workflow/checks.md#the-list-file) |
| `frame-log` | For measuring, not for games: sums every timing counter of `FrameStats` over a range of frames, prints them as one block and ends the program | Ends the program after the last frame of the range | `./x ps2 <game> --release --features=bevy_ps2/frame-log` | [Performance](performance.md#measuring-a-whole-run) |
| `reflect` | Bevy's reflection (types that can be looked into at run time, `App::register_type`) | About 430 KiB of a console program, measured. Nothing in the engine uses it | `bevy_ps2 = { workspace = true, features = ["reflect"] }` in the game's `Cargo.toml` | [Performance](performance.md#what-a-game-pays-for-what-it-does-not-use) |

A debug feature of a game's own looks like this:

```toml
# The game's Cargo.toml
[features]
debug = ["bevy_ps2/debug"]
```

```sh
./x pc mygame --run --features=debug
```

## 6. Settings files

| File | What it sets | Guide |
|---|---|---|
| `<game>/assets/lod.toml` | The automatic levels of detail: how many coarser versions the converter makes of a model, their triangle counts, texture sizes, colours and distances, for the whole game, a kind of model, or one file. The keys are the same names as the custom properties (`LodLevels`, `LodTopTriangles`, `LodTopTexture`, `LodTriangles`, `LodTextures`, `LodColours`, `LodDistances`, `NoAutoLod`). Also `DrawCell`, the size in metres of the pieces a large mesh is cut into for the draw distance (0: not cut) | [Automatic levels of detail](lod.md#the-settings-at-a-glance), [Draw distance](draw-distance.md#large-meshes-cut-them-into-pieces) |
| `tools/build-settings/<setting>.toml` | The compiler settings that `--opt=<setting>` chooses between. They belong to the engine; a game picks one, it does not edit them | [Build settings](build-settings.md#the-settings) |
| `tools/size-guard.txt` | The recorded sizes of three example programs, which CI compares every build with | [Testing](testing.md#the-size-guard) |
| `tools/size-history.txt` | The size of every example's console program in every version, written by `tools/size-history.py` | [How large the programs are](program-sizes.md#keeping-this-page-up-to-date) |

What an artist sets in Blender (custom properties and names) is in
[From Blender to the PS2](blender/in-the-game.md#every-property-and-name-in-one-table).

## 7. Options of the tools

`./x` calls these for you. Run by hand, they take these options.

| Tool | Options | What it does | Guide |
|---|---|---|---|
| `tools/assets.py <assets-folder> <out-folder>` | none | Prepares a whole assets folder as `./x` does | [Assets](assets.md#tools-you-can-run-by-hand) |
| `tools/gltf2scene.py scene.glb [out-folder [prefix]]` | `--max-size=<pixels>` (default 256): the longest side a texture may keep. `--ledge-top`, `--ledge-wall`, `--ledge-length`, `--ledge-drop`, `--ledge-headroom`, `--ledge-cell` (each `=<number>`): the rule for grab points, see [Collision](climbing.md#grab-points-and-vaulting). `--lod-settings=<file>`: the `lod.toml` to read. `--lod-cache=<folder>`: where simplified meshes are remembered between builds. `--properties=<file>`: the game's `properties.json`, to check every custom property against; `--unknown-kind=warn`: a `Kind` the game does not have is then a warning, not an error ([Checks](workflow/checks.md#checks)) | One Blender export to a `.scn` scene file and its textures | [Assets](assets.md#tools-you-can-run-by-hand), [Automatic levels of detail](lod.md) |
| `tools/props.py merge <game.json> <out.json> --game=<name>` | `--self-test`: checks the rules and the converter's checks on `examples/workflow` | Joins what a game registered with the engine's table into `assets/properties.json`; also the checks the converter and the Blender add-on share | [The list file](workflow/checks.md#the-list-file), [Checks](workflow/checks.md#checks) |
| `tools/blender/build-addon.sh [out.zip]` | | Makes the Blender add-on's zip, `target/bevy_ps2_props.zip` | [Installing the add-on](workflow/addon.md#installing-the-add-on) |
| `tools/blender/test-addon.sh [blender]` | | Tests the add-on in a Blender without a window | [Installing the add-on](workflow/addon.md#testing-it) |
| `tools/img2qoi.py picture.png [out.qoi]` | none | One picture to `.qoi` | [Assets](assets.md#tools-you-can-run-by-hand) |
| `tools/lod.py --self-test` | | Checks the simplifier that makes the levels of detail | [Automatic levels of detail](lod/automatic.md#how-it-works) |
| `tools/build-report.py <converted-assets-folder>` | `--full`: the lists, not one line. `--name=<game>`. `--elf=<file>` or `--wasm=<file>`: the program, for its size | What a build holds against a PS2's budgets | [Performance](performance.md#the-build-report) |
| `tools/pc-test <program> [assets-folder]` | `-t <seconds>` (default 60): how long to wait for a result | Runs a PC program as a test | [Testing](testing.md#running-tests) |
| `node tools/web-test.mjs <game.wasm>` | `--frames <n>` (default 3000) | Runs a web program as a test, under Node | [Testing](testing.md#a-longer-self-test-on-the-web) |
| `tools/ps2-test <file.elf>` | `-t <seconds>` (default 20): how long the console may stay silent | Runs a program on the console as a test | [Testing](testing.md#running-tests) |
| `tools/matrix <pc or web or ps2> [examples]` | `--release` (pc, web), `--debug` (ps2), `--list`: only print the examples it would take | Every example, one after another, with a table at the end. This is what CI runs | [Testing](testing.md#what-ci-runs) |
| `tools/size-guard.py <ps2 or web>` | `--build`: build the three programs first. `--record`: write down the sizes as they are now | Compares three programs' sizes with the recorded ones | [Testing](testing.md#the-size-guard) |
| `tools/size-by-crate.py <program.elf> [<after.elf>]` | `--top <n>` (default 30): how many symbols to list. `--all`: every crate, not only those above 1 KiB | Which crate each part of a console program comes from; with two programs, the difference | [Program size](optimise/program-size.md) |
| `tools/size-history.py <add, write or check>` | `add <version> <folder>` records a folder's `.elf` files, with `--how=<ci, built or written>`, `--date=<date>` and `--label=<text>`; `write` writes the tables of the page; `check` fails if they are out of step. `--self-test`: checks the tool itself | Keeps the sizes of every example's console program, version by version | [How large the programs are](program-sizes.md#keeping-this-page-up-to-date) |
| `tools/gallery.py` | `--run`, `--no-build`, `--docs`, `--self-test`, `--port=<n>`, `--out=<folder>` | The examples' gallery and this book as a site | [The examples' gallery](gallery.md#building-and-serving-it) |
| `tools/check-docs.py` | `--web`: also list the links to the web (they are not fetched) | Checks this book: links, and that every type, example, property and feature is described | [Contributing](../CONTRIBUTING.md) |
| `tools/make-iso.sh <elf> <assets> <out.iso> [id]` | | Makes a disc image; `./x … --iso` calls it | [Disc images](disc-images.md) |

## 8. Which wins

When the same thing is set in two places, the one nearer to the run wins:

1. An environment variable (PC) or an option in the page's address (web).
2. The game's `Cargo.toml` (`ram_mb`, `vram_mb`, `test_frames`).
3. What the game's code asks for (`DisplaySettings`: the TV standard, the clock, the
   picture's shape).
4. The engine's default, which is always what a real PlayStation 2 has or does.

On a console only the last two exist: nothing outside the program can change it.
