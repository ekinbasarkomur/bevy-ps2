# Troubleshooting

What the messages mean and what to do about them. If yours is not here, please
[open an issue](https://github.com/ekinbasarkomur/bevy-ps2/issues) with the full output.

- [Failures while the game runs](#failures-while-the-game-runs): panic, fault, out of memory
- [Building](#building)
- [Running on a console](#running-on-a-console)
- [Running on a PC or the web](#running-on-a-pc-or-the-web)
- [The picture](#the-picture) and [sound](#sound)
- [Questions](#questions)

## Failures while the game runs

Every failure says what it is: on the TV, on the development machine if one is
listening, in the terminal on a PC and in the page's log on the web. A game started
from a disc has no other way to tell you. `examples/oops` fails in each way on purpose,
so you can see them.

### `PANIC: …` (status 101)

A Rust panic: an index past the end of an array, an `unwrap()` on nothing, an overflow
in a debug build, or the engine refusing something. The message names the file and
line. On the console it is drawn over whatever was on screen, and the program stops.

Panics you may meet from the engine:

| Message | Cause |
|---|---|
| `could not load the level or the character: Err(File(Error(-…)))` (from the starter's own code) | A file is missing where the game runs. Is it in `assets/`, in the folder its prefix asks for? Was the game started with `./x`, which copies the assets next to it? |
| `… Err(Format)` | The `.scn` is from another version of the converter. Build again with `./x` |
| `out of video memory: 256x256 texture needs … KB, … KB free of the PS2's 4 MB` | Too many or too large textures. See [budgets](performance.md#memory-budgets); fewer colours (palette textures) take a quarter of the space. To try them anyway on a PC or the web: `PS2_VRAM_MB=8` or `?vram=8` |
| `out of video memory: … texture needs … KB, … KB free in one piece of the 8 MB asked for (a PS2 has 4 MB)` | The same in a run that was started with more video memory than a PS2's: that is full too |
| `out of video memory: the depth buffer needs … KB, …` | Textures were loaded before the first frame with a camera filled video memory. A 3D game has 0.9 MB for textures |
| `stack overflow: the program used more than its 128 KB of stack …` | Too deep a call chain, or a large array as a local variable. Put large data in a `Vec` or a `static` |
| `the graphics chip did not finish drawing (it is waiting for data that never came)` | A malformed drawing packet. With `Ps2Plugin` this should not happen: please report it |
| `softgs: … is not modelled` (PC and web only) | The game used a graphics feature the software model does not have, through `ps2-gs` directly. The model refuses rather than guess; see [Three platforms](PLATFORMS.md) |

### `OUT OF MEMORY: … bytes requested with … of 27262976 in use. A PS2 has no more.`

The heap limit of 26 MiB was reached; a panic follows. It is the same number on every
platform, so this shows up on a PC first. `ps2_rt::heap::used()` and `peak()` tell you
how close you are. To try something a PS2 could not hold, off the console only:
`PS2_RAM_MB=64 ./x pc game --run`, or `?ram=64` in the page's address. (Video memory is
not part of this limit; it has its own, `PS2_VRAM_MB`.)

### `FAULT: …` (status 102, console only)

The CPU itself refused to go on: a read or write at an address that does not exist, an
unknown instruction. Rust's checks turn most mistakes into panics long before that;
`unsafe` code can still get here.

For example:

```text
FAULT: read from an address that does not exist
address 0x00000010
at 0x0012a4c8 (called from 0x0012a3f0), stack 0x01ffe2a0
(addr2line -e game.elf turns the two code addresses into lines)
```

The two code addresses can be turned into source lines with the toolchain's
`addr2line` on the debug build's `.elf`:

```sh
docker run --rm -v "$PWD":/src -w /src ps2dev-local \
  mips64r5900el-ps2-elf-addr2line -e target/ps2/debug/game.elf 0x0012a4c8 0x0012a3f0
```

### `pc-test: TIMEOUT or crash before a result` / `web-test: no result within N frames (hang or crash)` / `ps2-test: TIMEOUT …` (status 124)

The program never printed `PS2TEST status=N`. Either it has no checks (a game without
a `checks` system is not a test: use `--run`), or it stopped before reaching them: look
at the output above the line. On the web the runner gives up after 3000 frames (it says
how many): a self-test longer than that needs `test_frames` in the game's `Cargo.toml`
([Testing](testing.md#a-longer-self-test-on-the-web)). On a console the log is kept next to the program
(`target/ps2/<profile>/<game>.elf.log`).

## Building

| Message | Cause and cure |
|---|---|
| A long download at the first build | rustup is fetching the toolchain pinned in `rust-toolchain.toml`, and cargo the crates. It needs a network connection once |
| `no such game: x (have: …)` | The name is not a folder in `games/` or `examples/` |
| `… is not a game: there is no such folder` / `… a game is a folder with a Cargo.toml and src/` | A path was given to `./x` (anything with a `/`, or `.`) and it is not a game's folder. A bare name means a folder in `games/` or `examples/` |
| `engine not found: …` | The `./x` inside a game of its own could not find bevy-ps2: set `BEVY_PS2_HOME` to a checkout. See [A game in its own repository](own-repository.md#how-the-game-finds-the-engine) |
| `the bevy-ps2 at … is too old to build a game outside its own folder` | The engine that game's `./x` found is 0.10.1 or older: set `BEVY_PS2_HOME` to a newer checkout |
| `this engine (…) is version X, older than the Y that … asks for in its Cargo.toml` | A game outside the repository names a newer engine tag than this checkout: update the checkout (`git pull`), or point `BEVY_PS2_HOME` at a newer one |
| `note: … asks for bevy-ps2 X and is built with Y` | Not an error: the checkout is newer than the tag in the game's `Cargo.toml` |
| `name must be 1-8 of a-z, 0-9, - or _, starting with a letter` | `./x new` wants a short lower-case name: it becomes the package name and file names on a disc |
| `ModuleNotFoundError: No module named 'PIL'` / `Pillow is not installed` | `pip install -r requirements.txt`, in a virtual environment where the system's Python refuses (macOS, recent Linux): [Getting started](getting-started.md#python-packages). Needed as soon as a game has `.png`/`.jpg` pictures or a textured `.glb` |
| `assets: could not convert theme.mp3 (is ffmpeg installed?)` | Install `ffmpeg`, or provide the music as a 16-bit mono 24,000 Hz `.wav` yourself |
| `gltf2scene: …` | A problem in a Blender export: see [what the tools print](BLENDER.md#what-the-tools-print) |
| `the Docker image ps2dev-local with the PS2 toolchain is missing` | Build the toolchain image once: `docker build -t ps2dev-local docker/` |
| `Docker is not installed: …` | `./x ps2` links inside a Docker image: install Docker. A PC or web build does not need it |
| `docker: permission denied …` | Your user may not use Docker: add it to the `docker` group, or use rootless Docker |
| `link failed` | The PS2 linker's own message is just above. Most often an undefined symbol: a C function declared in Rust that PS2SDK does not have |
| `linking abicalls files with non-abicalls files` | Harmless, and hidden by `./x`: see [Architecture](ARCHITECTURE.md#known-harmless-warning) |
| `r5900-fixup: N instruction(s) the PS2 cannot run in …` | The program contains an instruction the console's CPU lacks (64-bit multiply or divide, double-precision FPU, `ll`/`sc`). The lines above name each one and its address. It should not happen with ordinary Rust code: please report it with the program |
| `elf-size: the program is larger than the PS2 memory budget allows` | Code and data are over 4 MiB. Build with `--release`; take large `include_bytes!` data out of the program and load it as an asset |
| `error[E0433]: failed to resolve: use of undeclared crate or module 'std'` | There is no `std` on the console. Use `core::…` and `alloc::…` (`extern crate alloc;`) |
| `error: cannot find macro 'println'` / `format` / `vec` | `use ps2_rt::println;` for printing; `use alloc::{format, vec};` for the others |
| A Bevy crate fails to build for the console | Depend on the individual `bevy_*` crates with `default-features = false`, as the examples' `Cargo.toml` files do. Features that need `std` cannot be used |
| `make-iso: a and b get the same disc name; rename one of them` | Two asset paths have the same checksum. Rename either |
| `Cargo.lock` changes after `./x new` | Expected: your game is a member of the workspace. Do not commit that change to the engine's repository. A game [in a folder of its own](own-repository.md) (`./x new <path>`) has its own `Cargo.lock` and leaves the engine's alone |

## Running on a console

| Symptom | Cause and cure |
|---|---|
| `set PS2HOSTNAME to the IP address of the console` | `export PS2HOSTNAME=<address>`; ps2link shows the address on the TV |
| `ps2-test: PS2 not answering (is ps2link running?)` (status 69) | ps2link is not running, the address is wrong, or the console and your machine are not on the same network. The console must show ps2link's "Ready" screen |
| `ps2-test: another test holds the PS2` (status 75) | Two tests at once. Wait, or stop the other `ps2client` |
| The program starts but finds no files | Under ps2link, files are read from the folder `ps2client` was started in; `./x` takes care of that. Started some other way, the files must be where [the game looks](assets.md#how-a-game-finds-its-files) |
| `no sound: the sound driver (audsrv.irx) could not be loaded` | `audsrv.irx` is not next to the program. `./x` puts it in `target/ps2/<profile>/`; on a USB stick copy it along |
| `VU1 did not respond: 3D runs on the main CPU` | The vector unit did not answer in time; the game carries on, slower. Please report it with the console's model |
| A save fails with `NoCard` | No memory card in slot 1, or it is full or unformatted |
| The console hangs and cannot be reset over the network | A crash inside the console's kernel. Press the reset button and start ps2link again. A program that merely loops can always be reset remotely |
| The picture rolls or is black and white | The TV does not accept the console's video standard (PAL on an NTSC-only set, or the other way round). The engine uses the console's own region |

## Running on a PC or the web

| Symptom | Cause and cure |
|---|---|
| `./x pc game --run` opens no window | Only games built on `bevy_ps2` get one (a program that drives `ps2-gs` itself calls `bevy_ps2::desktop::install()` in its PC `main`, as `examples/gamepad` does). `--test` and a plain build never open one |
| `no window (…): the game runs without one` | The machine has no display the window could open on (a server, an SSH session without forwarding). The game runs on; `PS2_DUMP=frame.ppm` writes the picture to a file, and `./x web game --run` shows it in a browser on another machine |
| `no sound (…): the game runs silent` | There is no sound device, or it could not be opened (in use, or no ALSA device on Linux). The game is otherwise unaffected; `PS2_AUDIO_DUMP=out.wav` writes its sound to a file |
| On Linux, `./x pc game --run` fails to build: `unable to find library -lxkbcommon`, `-lX11`, `-lwayland-client`, or `alsa.pc` / `alsa-sys` not found | The window and the sound output need system packages: `sudo apt install libx11-dev libxkbcommon-dev libwayland-dev libasound2-dev` (Debian, Ubuntu; other systems have the same libraries under similar names). Tests need none of them |
| The window opens and closes at once, or after a second | The program ended: several examples (`scene`, `triangle`, `selftest`) stop when their checks are done, on every platform. The line before `window: … frames presented` says how it ended |
| The sound stutters in the window | The machine was too busy to finish frames in time; the line printed when the window closes counts the gaps ("underruns"). A release build (`--release`) leaves more room |
| The page stays at "loading…" | Open the browser's developer console. Usually the `?game=` name is wrong, or the page was opened as a file instead of through `./x web … --run` |
| No sound in the browser | Browsers allow sound only after a key press or a click |
| The keyboard does nothing | Click the page (or the window) once so that it has the keyboard; keys are listed in [Input](input.md#keyboard-and-mouse) |
| The mouse does nothing | Click the game's picture (or the window) first: that gives the game the mouse, for the right stick and the triggers. Escape gives it back. In the window the mouse stops turning the stick at the screen's edge; move it back |
| The game starts playing by itself, or ignores the controller for a while | F1 or **Play by itself** was pressed: the game runs as its test does. Press F1 again to play ([Input](input/more.md#games-that-play-by-themselves)) |
| A game that plays itself in its test just waits in the window or the browser | That is on purpose: there a person plays. F1, or **Play by itself** on the page, lets it play by itself ([Input](input/more.md#games-that-play-by-themselves)) |
| Escape does not close the window | The first Escape gives the mouse back; the next one closes the window |
| A program runs on PC and console but not on the web | It has a frame loop of its own. A web page cannot block: only games built on `Ps2Plugin`, or programs that run to completion, work there |
| `RAM limit set to 64 MB (a PS2 has 32): what fits now may not fit on the console` | You asked for it (`PS2_RAM_MB`, `?ram=`, or `ram_mb` in the game's `Cargo.toml`). Remove it before trusting a result |
| `Video memory set to 8 MB (a PS2 has 4): what fits now may not fit on the console` | You asked for it (`PS2_VRAM_MB`, `?vram=`, or `vram_mb` in the game's `Cargo.toml`). `PS2_VRAM_MB=4` or `?vram=4` gives a PS2's back for one run; see [Three platforms](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments) |
| `video memory cannot be 2 MB: whole megabytes from 4 (a PS2's) to 64. Staying at 4 MB`, or `PS2_VRAM_MB=… is not a number of megabytes: …` | The size asked for is not one the software chip takes. The program runs with a PS2's 4 MB |
| `note: ram_mb and vram_mb in …'s Cargo.toml are for the PC and the web; the console build has …` | `./x ps2` saying that the game's own memory sizes do not apply to it. Nothing is wrong |
| The game is slow on the PC in a debug build | The software model of the graphics chip draws every pixel on the CPU. Use `--release` to play; tests set `PS2_FAST=1` and do not wait for real time |

## The picture

| Symptom | Cause and cure |
|---|---|
| Blender colours are too dark or too bright | Exports made before the colour fix look brighter after a rebuild (see the changelog). Colours now match Blender's colour picker |
| Faces missing, seen from one side only | Normals point the wrong way, or the material needs backface culling off: [common mistakes](BLENDER.md#common-mistakes) |
| Surfaces far away flicker through each other | `far / near` of the camera is too large for a 16-bit depth buffer |
| A hole in a large floor near the camera | A triangle wider than 2047 pixels is not drawn by the graphics chip; the engine cuts to a guard band, but subdivide very large faces |
| Something is not where you think it is: a collider, a trigger, a spawn point | Draw it. `DebugPlugin` shows every collider and the level's collision at SELECT + L1 + □ and lets you fly round the level: [Debugging a running game](debugging.md) |
| Text shows `?` | The built-in font has capitals, digits and punctuation from space to underscore only |
| A texture looks blocky | Textures are not smoothed (bilinear filtering is on the roadmap) |
| Text or a meter is off the bottom of the screen on some consoles | An NTSC picture is 448 lines, a PAL one 512. Place things relative to `display.screen.height`, and keep within ±200 of the middle |
| A shaded or textured mesh differs slightly between console and PC | Colour-shaded triangles are exact; textured ones follow the console's arithmetic but a few pixels can still differ: [Three platforms](PLATFORMS.md) |

## Sound

| Symptom | Cause and cure |
|---|---|
| `play_music` returns `Err(Format)` | The file is not 16-bit mono at 24,000 samples a second. Give the build an `.mp3`/`.ogg`/`.flac` and let it convert, or convert the `.wav` yourself |
| A sound does not play when many do | All 8 voices are busy with looping sounds |
| Distortion | The mix is at its ceiling: `Audio::peak()` reads 32767. Lower the volumes |

## Questions

**Do I need a PlayStation 2?** Not to start: the PC and web builds run the same game
under the same limits. To know that it is fast enough, and before you call anything
finished, yes.

**Does it run in an emulator?** Emulators are not a target of this project and nothing
here is tested in one. The programs are ordinary PS2 programs, so they may well run;
reports are welcome, but a difference between an emulator and a console is the
emulator's.

**Can I use `std`, threads, async, the rest of Bevy?** No `std`. One thread. Bevy's
core (app, ECS, time, input, transforms, math, states) works; its renderer, UI, audio,
scenes and reflection-heavy parts need `std` or far more memory, and this project
supplies its own plugins instead.

**Can I sell a game made with this?** The engine is MIT-licensed. A built game also
contains PS2SDK and other third-party code with their own terms, which matter when you
distribute it: read [THIRD_PARTY.md](../THIRD_PARTY.md). This is not legal advice.

**Why Docker?** The PS2's C toolchain and PS2SDK come as a Docker image, which saves
building GCC yourself. Rust compiles the game outside it; only the final link step and
the disc image builder run in the container.

**Which PS2SDK do I get?** `docker/Dockerfile` names the upstream `ps2dev/ps2dev` image by
its digest, so everyone who builds the toolchain image gets the same compiler and PS2SDK,
today and next year. To move to a newer one, find the digest that `latest` has now, put it
in the `FROM` line with the date, rebuild the image and run the console checks again:

```sh
docker buildx imagetools inspect ps2dev/ps2dev:latest      # prints "Digest: sha256:..."
```

Without Docker, the registry answers the same question:

```sh
TOKEN=$(curl -s "https://auth.docker.io/token?service=registry.docker.io&scope=repository:ps2dev/ps2dev:pull" |
    python3 -c 'import json, sys; print(json.load(sys.stdin)["token"])')
curl -sI -H "Authorization: Bearer $TOKEN" -H "Accept: application/vnd.oci.image.index.v1+json" \
    -H "Accept: application/vnd.docker.distribution.manifest.list.v2+json" \
    https://registry-1.docker.io/v2/ps2dev/ps2dev/manifests/latest | grep -i docker-content-digest
```

## The features of this chapter, one by one

### Crash screens

#### What it is

Every failure says what it is: a Rust panic, a CPU fault, a stack overflow, running out
of memory. On the console the message is drawn on the TV over whatever was on screen, and
sent to the development machine if one is listening. A game started from a disc has no
other way to tell you what went wrong.

#### Turn it on

Nothing to do: the runtime (`ps2-rt`) installs this in every program, with or without
`Ps2Plugin`. On a PC the message goes to the terminal, on the web to the page's log.

#### Smallest example

```sh
./x ps2 oops --release --run     # fails on purpose, in the way assets/oops.txt names
```

```text
FAULT: read from an address that does not exist
address 0x00000010
at 0x0012a4c8 (called from 0x0012a3f0), stack 0x01ffe2a0
(addr2line -e game.elf turns the two code addresses into lines)
```

#### Settings and defaults

There is nothing to set. What each failure looks like:

| Failure | Message | Exit status |
|---|---|---|
| A Rust panic | `PANIC: …`, with the file and line | 101 |
| A CPU fault (console only) | `FAULT: …`, with the address and two code addresses | 102 |
| A stack overflow | `stack overflow: the program used more than its 128 KB of stack …`, as a panic | 101 |
| Out of memory | `OUT OF MEMORY: … bytes requested with … of 27262976 in use. A PS2 has no more.`, then a panic | 101 |
| Out of video memory | `out of video memory: …`, as a panic | 101 |

#### Blender properties

None: this is set in code.

#### Example program

- [`oops`](#the-oops-example): panics, faults, overflows its stack or runs out of
  memory on purpose, to show each message.
- [`spin`](measuring.md#the-spin-example): hangs on purpose, to show that a stuck program cannot
  lock up the console.

#### Used in

Nothing to look for in the examples' code: this is a tool or an option of the build, not
something a program names.

#### Cost and limits

- Console status: **run on a real PlayStation 2**.
- The program stops after the message; nothing is recovered.
- The stack is checked once a frame on the console, so an overflow is reported as a
  panic a little after it happened.
- The memory limits are the same on every platform (26 MiB of heap, 4 MB of video
  memory), so these failures show up on a PC first.
- Turning a fault's code addresses into source lines needs the toolchain's `addr2line`
  on the debug build's `.elf`.

#### Guide and reference

- Guide: [Troubleshooting: Failures while the game runs](#failures-while-the-game-runs),
  [Performance: Memory budgets](performance.md#memory-budgets)
- Reference: the exit statuses are in [Testing: The protocol](testing.md#the-protocol)
- Related features: [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere),
  [Debugging tools](debugging.md#debugging-tools), [More memory than a PS2 has](PLATFORMS.md#more-memory-than-a-ps2-has)

## The examples of this chapter

### The `oops` example

#### What it shows

A program that fails on purpose, to show what each kind of failure looks like on the TV: a
panic, a CPU fault, a stack overflow or running out of memory.

#### Picture

![The example oops on screen](images/examples/oops.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc oops --run` |
| In a browser | `./x web oops --run` |
| On a console | `./x ps2 oops --release --run` |
| Its checks | `./x pc oops --test`, `./x web oops --test`, `./x ps2 oops --release --test` |

#### Controls

None.

#### What it checks

No named checks. None: it fails on purpose, with status 101 or 102. The sweeps of every
example leave it out on a PC and on the web

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Assets by name](assets.md#assets-by-name) | the file `assets/oops.txt` |
| [Files on the development machine](assets.md#files-on-the-development-machine) | `fs` at `src/lib.rs` line 35 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 1 file in `examples/oops/assets/`. The build converts them ([Assets and file
  names](assets.md)).

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/oops/src/lib.rs`; `assets/oops.txt` names the way it fails: `panic`, `fault`,
`stack` or `memory`.

#### See also

- Guide: [Failures while the game runs](#failures-while-the-game-runs)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
