# Getting started

This page takes you from a computer with nothing installed to a game running on a PC, in
a browser and on a PlayStation 2. You need a console only for the last part; everything
else works without one.

**At the end of this page you will have** the tools installed on macOS, Linux or
Windows (through WSL); the engine's code on your machine; an example built and checked
on your computer, played in a window and in a browser, and (if you have a console with a
network adapter) run on a real PS2; and a game of your own, ready for
[Your first game](first-game.md).

It takes about half an hour, most of it waiting for downloads and the first build.

On this page: [the path](#the-path-at-a-glance) · [what you need](#what-you-need) ·
[installing](#installing-step-by-step) · [get the code](#get-the-code) ·
[Python packages](#python-packages) · [a PC](#first-run-a-pc) ·
[a browser](#first-run-a-browser) · [the gallery](#the-examples-in-the-gallery) ·
[a PlayStation 2](#first-run-a-playstation-2) · [your own game](#your-own-game) ·
[the six modes](#the-six-modes) · [environment variables](#environment-variables) ·
[the API documentation](#the-api-documentation) ·
[if something goes wrong](#if-something-goes-wrong).

## The path at a glance

| Step | What you do | You need |
|---|---|---|
| 1 | [Install the tools](#installing-step-by-step) | A terminal, an internet connection |
| 2 | [Get the code](#get-the-code) | git |
| 3 | [Install the Python packages](#python-packages) | Python 3 |
| 4 | [Run an example on the PC](#first-run-a-pc): `./x pc quads --test` | Rust (fetched for you), a C linker |
| 5 | [Play it in a browser](#first-run-a-browser): `./x web rally --run` | Any current browser |
| 6 | [Run it on a PlayStation 2](#first-run-a-playstation-2): `./x ps2 quads --release --test` | Docker, a console with ps2link |
| 7 | [Make your own game](#your-own-game): `./x new mygame` | |

Steps 1 to 5 are enough to make a whole game: the PC and browser builds keep to the
console's memory limits, so what runs there fits on the console
([Three platforms](PLATFORMS.md)).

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

### Why each tool

| Tool | What it is | Why this project needs it |
|---|---|---|
| **rustup** | The installer and version manager of Rust | Rust is the language of the engine and the games. rustup reads `rust-toolchain.toml` and fetches the exact compiler version the project is built with |
| **A nightly Rust** | A daily build of the Rust compiler, as opposed to the six-weekly *stable* one | Building for the PS2 needs two features only nightly has: a target described in a file of our own (`ps2-ee.json`), and building Rust's own `core` and `alloc` for it |
| **A C linker** | The program that joins compiled pieces into one program | Rust uses the system's linker for PC builds, and to build some crates' build scripts |
| **Python 3** | A scripting language | `./x`'s helpers are Python: they prepare the assets (Blender scenes, pictures, sounds), serve the web page, check sizes |
| **Pillow** | A Python library for pictures | Turns `.png` and `.jpg` into the textures the console reads |
| **Node.js** | JavaScript outside a browser | Runs a web build's tests, with no browser window, and takes the gallery's pictures |
| **Docker** | Runs a prepared Linux system, an *image*, in a box | The PS2's own C toolchain (PS2SDK and its GCC) comes in an image. `./x ps2` links the console program inside it, so you never install that toolchain |
| **ps2link** and **ps2client** | A program on the console that waits for programs over the network, and its partner on your computer | Send a game to the console, see what it prints, and read its files from your computer while it runs |

## Installing, step by step

Open a terminal (on macOS: the Terminal app; on Windows: see [Windows](#windows-use-wsl)
first). Commands in grey boxes are typed there; lines after `#` are comments, not to be
typed.

### macOS

```sh
xcode-select --install        # Apple's command line tools: git, clang (the C linker), python3
```

A window asks to install them; accept. If they are already there, the command says so.
Then, optionally, from [Homebrew](https://brew.sh): `brew install ffmpeg node` (music
files and web tests) and [Docker Desktop](https://www.docker.com/products/docker-desktop/)
for console builds. The PC window needs nothing more on macOS.

### Linux

On Debian or Ubuntu:

```sh
sudo apt update
sudo apt install build-essential git curl python3 python3-venv
# for the PC window, music and console builds, if you want them:
sudo apt install libx11-dev libxkbcommon-dev libwayland-dev libasound2-dev ffmpeg
```

Other distributions have the same packages under similar names. Node.js 20 from
[nodejs.org](https://nodejs.org) (the distribution's own may be older), and Docker
Engine from [docs.docker.com](https://docs.docker.com/engine/install/), if you want them.
After installing Docker, add yourself to the `docker` group
(`sudo usermod -aG docker $USER`, then log out and in) so that `./x` may use it.

### Windows: use WSL

`./x` is a bash script and the tools are Unix tools, so on Windows the project runs
inside **WSL** (Windows Subsystem for Linux): a real Linux, built into Windows. In
PowerShell, opened as administrator:

```powershell
wsl --install
```

Restart when asked, then open **Ubuntu** from the Start menu and choose a user name and
password. From then on, everything happens in that Ubuntu terminal: follow
[Linux](#linux) above.

A few things to know about WSL:

- **Keep the code inside Linux**, in your Linux home folder (`~/`), not under `/mnt/c/`.
  Builds there are much faster, and Windows' git cannot change the files' line endings
  (which breaks `./x` with `bad interpreter`).
- **The browser is Windows' own.** `./x web rally --run` serves inside WSL, and
  <http://localhost:8000/?game=rally> opens it in Edge or Chrome on Windows.
- **The PC window** works on Windows 11, whose WSL shows Linux windows by itself. Where
  it does not, play in the browser instead: it is the same game.
- For console builds, install [Docker Desktop](https://www.docker.com/products/docker-desktop/)
  on Windows and switch on its WSL integration (Settings, Resources, WSL integration).

### Rust

On every system, install rustup with the command from [rustup.rs](https://rustup.rs):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Accept the default choices. Then **open a new terminal** (so that it finds `cargo`), and
check:

```sh
rustup --version
```

It prints a version line, such as `rustup 1.29.3 (edbc831ce 2026-11-02)`. You do not choose a Rust version:
the first `cargo` or `./x` command in the project's folder fetches the one the project
names, and later ones use it.

## Get the code

```sh
git clone https://github.com/ekinbasarkomur/bevy-ps2
cd bevy-ps2
```

Every command on this page is run in that folder. Check that the pinned Rust arrives:

```sh
rustc --version
```

The first time, rustup downloads the toolchain (a few hundred MB, a minute or two), then
prints:

```text
rustc 1.102.0-nightly (2c3183f9c 2026-12-15)
```

(The nightly is named `nightly-2026-12-16` in `rust-toolchain.toml`; the compiler in it
dates from the day before. That is normal. The numbers change when the project moves to
a newer nightly.)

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

The last line ends with `Successfully installed pillow-…`. Switch the environment on
(the second line) in every new terminal before using `./x`; the prompt then starts with
`(.venv)`. `.venv/` is ignored by git. Without Pillow the build stops with `Pillow is
not installed`.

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

(The `work`, `period` and `Time` figures on the second line are this machine's and
differ a little from run to run; the checks and the checksum do not.)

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

*WebAssembly* is a kind of program a browser can run, at nearly the speed of a native
one; Rust can compile to it, which is how the console's game runs on a web page.

The page shows the picture and, beside it (below it in a narrow window), what the game
prints. When a program ends, a line under the picture says so: `The program ended
(status 0).`, or `The program stopped with an error: …` after a panic or a crash, with
the last picture left standing.

Ctrl-C in the terminal stops the server. `./x web <game> --test` runs a game's checks
under Node instead of serving it.

## The examples in the gallery

The engine comes with more than fifty examples: one program per feature, and a few small
complete games ([the list](../README.md#examples)). The easiest way to look round them
is the **gallery**: one web site with every example running in the browser, its code
beside it with line numbers, its files, and its 3D models shown as they look in a game.

- **On the project's web site** the gallery is ready: open it, pick a card, play, and
  read the code while it runs.
- **On your machine**, build it yourself:

  ```sh
  ./x gallery --run          # build everything, then serve it on http://localhost:8000/
  ```

  The first run compiles every example and takes several minutes; later ones take
  seconds. [The examples' gallery](gallery.md) has the details.

Any one example is also a command away: `./x web <name> --run` or `./x pc <name> --run`,
with the names from the gallery's cards or the `examples/` folder.

## First run: a PlayStation 2

What you need on the console's side: a PlayStation 2 that can start homebrew programs,
with a network adapter (built into the slim models), running
[ps2link](https://github.com/ps2dev/ps2link), and connected to the same network as your
computer. ps2link shows the console's address on the TV. On your computer:
[ps2client](https://github.com/ps2dev/ps2client) (build it from its source; it is a
small C program) on your `PATH`, and Docker.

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

Every console build also prints how much of the console's memory the program takes,
`elf-size: program uses … KiB of RAM (budget 4096 KiB)`, and fails if the program is
over that budget or contains an instruction the PS2's processor cannot run
([The PlayStation 2, explained](ps2-explained.md#the-limits-that-shape-every-game)).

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
[Your first game](first-game.md), turns it into a small game. To understand the code
you will find in it first, read [Rust in brief](rust-in-brief.md) and
[Bevy in brief](bevy-in-brief.md).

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

The ones used most. Every variable, with its values and its default, and every other
switch of the build is in [Settings and environment variables](settings.md).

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

What most often goes wrong at each step:

| Step | You see | What to do |
|---|---|---|
| Rust | `cargo: command not found` | Open a new terminal after installing rustup; or run `. "$HOME/.cargo/env"` |
| Rust | `error: linker 'cc' not found` | Install a C linker: `xcode-select --install` on macOS, `sudo apt install build-essential` on Debian and Ubuntu |
| Get the code | `/bin/bash^M: bad interpreter` | The files were checked out with Windows line endings. Clone again inside WSL, in `~/` |
| Python | `Pillow is not installed`, or `externally-managed-environment` from pip | Use the virtual environment of [Python packages](#python-packages), and switch it on in each new terminal |
| PC window | A build error that names `x11`, `xkbcommon`, `wayland` or `alsa` | The Linux packages for the window: see [Linux](#linux). `--test` does not need them |
| Browser | `Address already in use` | Something else (perhaps another `./x web --run`) serves on port 8000: stop it with Ctrl-C in its terminal |
| Browser | Another game than the one you built, or an error that a file is missing | The address must end with `?game=<name>`, the game you built: without it the page asks for `quads` |
| Console | `Docker is not installed`, or `the Docker image ps2dev-local … is missing` | Install Docker; build the image once with `docker build -t ps2dev-local docker/` |
| Console | `set PS2HOSTNAME to the IP address of the console` | `export PS2HOSTNAME=<address>`, as ps2link shows it on the TV |

[Troubleshooting](troubleshooting.md) lists every message you may meet and what to do
about each.

## Where to go next

- [Your first game](first-game.md): turn the starter into a small game, step by step.
- [The PlayStation 2, explained](ps2-explained.md): the machine your game runs on.
- [Rust in brief](rust-in-brief.md) and [Bevy in brief](bevy-in-brief.md): the language
  and the engine, as much as a game needs.
- [The book's contents](README.md): every guide.

## The examples of this chapter

### The `hello` example

#### What it shows

The smallest program: it prints one line and reports success.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc hello --run` |
| In a browser | `./x web hello --run` |
| On a console | `./x ps2 hello --release --run` |
| Its checks | `./x pc hello --test`, `./x web hello --test`, `./x ps2 hello --release --test` |

#### Controls

None: it prints its lines and ends.

#### What it checks

No named checks. It prints one line and reports success (`ps2_rt::test::finish(0)`):
`--test` passes when the program gets that far.

#### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/hello/src/lib.rs`.

#### See also

- Guide: [First run: a PC](#first-run-a-pc)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `quads` example

#### What it shows

A Bevy game loop: 500 bouncing quads and a square that the player steers. After 150 frames
it checks timing, input and the picture, and keeps running.

#### Picture

![The example quads on screen](images/examples/quads.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc quads --run` |
| In a browser | `./x web quads --run` |
| On a console | `./x ps2 quads --release --run` |
| Its checks | `./x pc quads --test`, `./x web quads --test`, `./x ps2 quads --release --test` |

#### Controls

Left stick or d-pad: move the square. Cross: make it flash.

#### What it checks

7 checks in a run on a PC (`./x pc quads --test`); the program prints each with `ok` or
`FAIL`:

- all quads are drawn
- one frame per vertical blank
- Time matches the frame count
- Time delta is one frame
- marker is on top at the top-left corner
- player square is at the centre
- picture is identical to the reference

The source has 8 `.check(` calls: some run more than once, or only on some platforms.

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 79 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 42 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 125 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 123; `GamepadButton` at line 141 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 168 |
- **Engine types:** [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/quads/src/lib.rs`.

#### See also

- Guide: [First run: a PC](#first-run-a-pc)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
