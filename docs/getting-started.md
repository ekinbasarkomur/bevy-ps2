# Getting started

This page takes you from a fresh clone to a game running on a PC, in a browser and on a
PlayStation 2. You need a console only for the last part.

## What you need

| To do this | You need |
|---|---|
| Build and test on a **PC** | Linux (or WSL, or another Unix with bash), [rustup](https://rustup.rs), a C linker (`gcc` or `clang`, for Rust's host builds), Python 3 |
| ... with pictures (`.png`, `.jpg`) or textured Blender scenes among the assets | [Pillow](https://pypi.org/project/pillow/): `pip install -r requirements.txt`, see [Python packages](#python-packages) |
| ... with music as `.mp3`, `.ogg`, `.flac` or `.m4a` | `ffmpeg` |
| Play on the PC **in a window** (`./x pc <game> --run`) | macOS: nothing more. Linux: the development packages for X11, Wayland and ALSA; on Debian and Ubuntu `sudo apt install libx11-dev libxkbcommon-dev libwayland-dev libasound2-dev`. Tests and plain builds need none of them |
| Play in a **browser** | The above and any current browser; nothing else (`./x web <game> --run` serves the page with Python) |
| Run the **web tests** | [Node.js](https://nodejs.org) (20 is what is used here) |
| Build **PS2 programs** | Docker, and the toolchain image built once: `docker build -t ps2dev-local docker/` |
| Run on a **real console** over the network | A PlayStation 2 with a network adapter running [ps2link](https://github.com/ps2dev/ps2link), on the same network as your machine, and [ps2client](https://github.com/ps2dev/ps2client) on your `PATH` |
| Run on a console **without a network** | A way to start homebrew programs (a launcher such as wLaunchELF) and a USB stick |
| Make a **disc image** for a loader such as OPL | Docker again (the image contains `xorriso`); see [Disc images](disc-images.md) |
| Change the **3D art** | [Blender](https://www.blender.org) 4.2 or newer (the files here were made with 4.3); see [From Blender to the PS2](BLENDER.md) |

You do not install a Rust version yourself. The repository pins a nightly toolchain in
`rust-toolchain.toml` (with `rustfmt`, `clippy`, the standard library's source for the
console build and the WebAssembly target), and rustup fetches it the first time you run
`cargo` or `./x` here.

Nothing needs a PlayStation 2 development kit, a BIOS file or an emulator.

## Get the code

```sh
git clone https://github.com/ekinbasarkomur/bevy-ps2
cd bevy-ps2
```

## Python packages

The asset tools need one Python package, Pillow, as soon as a game has pictures or
textured Blender scenes (most examples do; `rally` and `quads` do not). It is listed in
`requirements.txt`. On macOS and on recent Linux systems the system's Python refuses
`pip install`, so use a virtual environment, once:

```sh
python3 -m venv .venv
. .venv/bin/activate              # fish: source .venv/bin/activate.fish
pip install -r requirements.txt
```

and switch it on (the second line) in every new terminal before using `./x`. `.venv/`
is ignored by git. Without Pillow the build stops with `Pillow is not installed`.

## First run: a PC

```sh
./x pc quads --test
```

The first build compiles Bevy and takes a few minutes; later ones take seconds. You
should see the example's checks and a verdict:

```text
quads
frame 150: 502 quads, work 5345 us, period 20000 us (50 Hz), Time 3.009 s, gamepads 0
  ok    all quads are drawn
  ok    one frame per vertical blank
  ok    Time matches the frame count
  ok    Time delta is one frame
  ok    marker is on top at the top-left corner
  ok    player square is at the centre
framebuffer crc32 = 0x3d83e41d
  ok    picture is identical to the reference
7 passed, 0 failed
PS2TEST status=0
pc-test: PASS quads
```

What just ran is the game itself, built for your machine. It drew every frame through a
software model of the PS2's graphics chip, inside a PS2's memory limits, and then
compared the picture's checksum with the one a real console produces. (The work time
is this machine's, not a console's.) A test opens no window and uses no sound device,
so it runs the same on a machine that has neither, such as a CI server.

To see and play the game, run it:

```sh
./x pc rally --run
```

A window opens with the picture a TV would show, at a TV's 4:3 shape and 50 frames a
second; the game's sound comes out of the speakers; and the keyboard and mouse are the controller:
W A S D are the left stick, the mouse is the right stick (click in the window first),
the arrow keys are the d-pad, Space is ✕, Enter is START (the full table is in
[Input](input.md#keyboard-and-mouse), and the terminal prints it when the window opens).
Escape gives the mouse back; Escape again, or closing the window, ends the game. A game
that plays by itself in its test waits for you here; F1 lets it play by itself (see
[Input](input.md#games-that-play-by-themselves)). `--run` builds the game with the `window`
feature of `bevy_ps2`, which `--test` and a plain `./x pc <game>` leave out.

Without a display the game still runs, with one line saying that there is no window.
To look at a picture there, write it to a file:

```sh
PS2_DUMP=frame.ppm ./x pc quads --run      # frame.ppm is in target/pc/debug/quads/
```

## First run: a browser

```sh
./x web rally --run
```

then open <http://localhost:8000/?game=rally>. This is the same game again, compiled to
WebAssembly, with the same keys as the window: W A S D are the left stick, the mouse is
the right stick (click the picture first; Escape gives the mouse back), the arrow keys
are the d-pad, Space is ✕, Enter is START, and a gamepad works if you plug one in (the
full table is in [Input](input.md#keyboard-and-mouse)). F1, or **Play by itself** under
the picture, starts the game again playing by itself. Sound starts after the first key press, because browsers insist.

The page shows the picture and, beside it (below it in a narrow window), what the game
prints. When a program ends, a line under the picture says so: `The program ended
(status 0).`, or `The program stopped with an error: …` after a panic or a crash, with
the last picture left standing.

`./x web <game> --test` runs a game's checks under Node instead of serving it.

## First run: a PlayStation 2

Build the toolchain image once (about 850 MB):

```sh
docker build -t ps2dev-local docker/
```

(The image is built on one fixed version of the ps2dev toolchain, named by its digest in
`docker/Dockerfile`; [Troubleshooting](troubleshooting.md) says how to move to a newer one.)

Then, with ps2link on the console's screen and its address in `PS2HOSTNAME`:

```sh
export PS2HOSTNAME=192.168.1.50          # your console's address, as ps2link shows it
./x ps2 quads --release --test           # build, send, run, PASS or FAIL
./x ps2 rally --release --run            # start a game and leave it running
```

`--test` resets the console over the network, sends the program, shows its output, and
ends with the program's verdict. A game's files (`assets/`) are read over the same link
while it runs.

Without a network adapter: build with `./x ps2 <game> --release`, copy
`target/ps2/release/<game>.elf` to a USB stick, and start it with a launcher. A game
that reads files needs them beside it; the simplest way to carry a whole game is a
[disc image](disc-images.md). A game with sound also needs `audsrv.irx` (it is in the
same `target/ps2/release/` folder) next to the program.

## Your own game

```sh
./x new mygame             # a name of up to 8 letters, digits, - or _
./x web mygame --run
```

That creates `games/mygame/` from a starter you can walk around in. The next page,
[Your first game](first-game.md), turns it into a small game.

`games/` is inside the engine's checkout (git ignores what is in it). To keep the game
in a folder and a repository of its own instead, give a path: `./x new ~/games/mygame`.
[A game in its own repository](own-repository.md) says how that works.

## The six modes

```text
./x <ps2|pc|web> <game> [--release] [--test | --run | --iso] [--report] [--features=<list>] [--opt=<setting>]
```

| | Debug (overflow checks, assertions) | Release (optimised) |
|---|---|---|
| PS2 | `./x ps2 game` | `./x ps2 game --release` |
| PC | `./x pc game` | `./x pc game --release` |
| Web | `./x web game` | `./x web game --release` |

`game` is a name in `games/` or `examples/`, or the path of a game
[outside the repository](own-repository.md), which builds into its own `target/`.
Without `--test` or `--run` the game is only built; `--iso` (PS2 only) also makes a disc
image. Every build says in one line what the game's assets hold, and warns where a PS2's
budget is exceeded or close; `--report` prints the lists behind that line
([Performance](performance.md#the-build-report)). A console release build can be
optimised for size instead of speed, or built in every such setting at once to compare
them: `--opt=<setting>`, see [Build settings for the console](build-settings.md).
`--features=<list>` passes cargo features on, on every platform. What is promised to be the same across the six, and what is not, is in
[Three platforms](PLATFORMS.md).

Where things end up:

| Platform | Output |
|---|---|
| PS2 | `target/ps2/<debug|release>/<game>.elf` (and `<game>.iso`), with the game's prepared assets and `audsrv.irx` beside it |
| PC | `target/<debug|release>/<game>` (built with the window by `--run`, without it otherwise); `--run` starts it in `target/pc/<debug|release>/<game>/`, where its assets are copied |
| Web | `target/web/<debug|release>/`: `<game>.wasm`, the page, and the game's prepared assets |
| All | `target/assets/<game>/`: the game's assets as the console reads them (see [Assets](assets.md)) |

## Environment variables

| Variable | Where | What it does |
|---|---|---|
| `PS2HOSTNAME` | `./x ps2 … --test/--run` | The console's address |
| `PS2DEV_IMAGE` | `./x ps2`, `--iso` | The Docker image with the PS2 toolchain (default `ps2dev-local`) |
| `PS2_REGION=ntsc` | PC | A 640x448 picture at 60 Hz instead of PAL's 640x512 at 50 Hz |
| `PS2_CLOCK=frame` | PC | The game's time steps exactly one TV frame per update, so a run repeats to the bit ([Display options](display.md#3-the-clock)) |
| `PS2_ASPECT=wide` | PC | The picture is drawn for a 16:9 TV and the window takes that shape |
| `PS2_DUMP=file.ppm` | PC | Writes each frame's picture to that file (the last frame stays); with `PS2_DUMP_FRAME=120` as well, only that frame |
| `PS2_FAST=1` | PC | Does not wait for real time between frames (tests set it) |
| `PS2_AUDIO_DUMP=file.wav` | PC | Writes the game's sound to that file, with or without a window |
| `PS2_WINDOW_FRAMES=300` | PC, `--run` | Closes the window after that many frames. Whenever the window closes, one line says how many frames it showed, how many samples went to the sound device and how often the device found none waiting |
| `PS2_RAM_MB=64` | PC | Pretends the machine has more RAM than a PS2's 32 MB; see [Three platforms](PLATFORMS.md) |
| `PS2_VRAM_MB=8` | PC | Pretends the machine has more video memory than a PS2's 4 MB (4 to 64), for experiments; see [Three platforms](PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments). Both can be set per game in its `Cargo.toml` instead |

## The API documentation

```sh
cargo doc --no-deps -p bevy_ps2 -p ps2-rt -p ps2-gs -p ps2-softgs -p ps2-pad -p ps2-image -p ps2-audio --open
```

`bevy_ps2` is the crate a game uses; its types are also described, with examples, in the
[Reference](reference.md).

## If something goes wrong

[Troubleshooting](troubleshooting.md) lists the messages you may meet and what to do
about each.
