# One game, three platforms, six modes

A game written with bevy-ps2 is one piece of code that builds for three *platforms*
(kinds of machine): the **PlayStation 2**, a **PC** and the **web** (a page in a
browser). Each is built in one of two modes, **debug** (slower, with extra checks) or
**release** (what you play):

```sh
./x ps2 quads            ./x ps2 quads --release
./x pc  quads            ./x pc  quads --release
./x web quads            ./x web quads --release
```

The PC and web versions exist so that you can make a game without a console on your
desk. That only helps if they are no more forgiving than the console, so the rule is:

> **If it runs on the PC or the web, it runs on the PS2.**

![Hundreds of small coloured rectangles on dark blue, a white bar in the top left corner and a yellow square in the middle, with a black border round the picture](images/quads.jpg)
*`quads` on a PlayStation 2, captured from the console's video output.*

![The same rectangles, bar and square, without a border](images/platforms/quads-pc.png)
*The same program on a PC: the frame `PS2_DUMP` wrote at frame 150 of
`./x pc quads --release --test`. The test compares this picture's checksum with the one
a console produced: `picture is identical to the reference`.*

## In this chapter

- [Building and running each](#building-and-running-each): what `./x` does for the
  console, a PC and the web, and what to change on its command line.
- [Seeing the picture](#seeing-the-picture): a TV, a window, a page, a file.
- [A window on the PC build](#a-window-on-the-pc-build): the feature behind
  `./x pc <game> --run`.
- [What is the same everywhere](#what-is-the-same-everywhere): the limits all three keep.
- [More memory than a PS2 has](#more-memory-than-a-ps2-has): raising those limits on
  purpose, for experiments.
- [Regions, the clock and wide screen](#regions-the-clock-and-wide-screen), in short.
- [What is not the same, and cannot be promised](#what-is-not-the-same-and-cannot-be-promised).

## Building and running each

`./x` is the one build command: `./x <ps2|pc|web> <game>`, then options. `<game>` is a
folder in `games/` (yours) or `examples/` (the engine's). Without an option the game is
only built; `--run` starts it and `--test` runs the game's own checks and ends with
their verdict, in the same way on all three. The game's code is the same on all three:
a library with no line that asks which platform it is on. What differs is how `./x`
wraps it.

**A PC.** `cargo`, Rust's build tool, makes an ordinary program for your machine.

From `x`, lines 378-392:

```sh
[ $ACTION = run ] && grep -q '^bevy_ps2[ .=]' "$HOME_DIR/Cargo.toml" && FLAGS+=(--features bevy_ps2/window)
rustflags
cargo build "${FLAGS[@]}"
# ...
case $ACTION in
    build) echo "built $BIN" ;;
    test)  tools/pc-test "$BIN" "$ASSETS" ;;
    run)   RUN=$T/pc/$PROFILE/$NAME; mkdir -p "$RUN"; assets_to "$RUN"
           BIN=$(cd "$(dirname "$BIN")" && pwd)/$NAME
           (cd "$RUN" && "$BIN") ;;
esac ;;
```

The first line is the only difference between `--run` and the rest: a run is built
with the [window](#a-window-on-the-pc-build). A test hands the program to
`tools/pc-test`, which starts it in a temporary folder with the game's assets (the
files it reads), prints what it prints, and stops at the line `PS2TEST status=N`. A run
copies the assets to `target/pc/<debug or release>/<game>/` and starts the game there.

**The web.** The same library is compiled to *WebAssembly*, a kind of program a browser
can run.

From `x`, lines 397-415:

```sh
rustflags -C link-arg=-zstack-size=131072 -C link-arg=--max-memory=1073741824
cargo rustc "${FLAGS[@]}" --lib --crate-type cdylib --target wasm32-unknown-unknown
# ...
case $ACTION in
    build) echo "built $OUT/$NAME.wasm" ;;
    test)  [ -z "$TEST_FRAMES" ] || export PS2_TEST_FRAMES="${PS2_TEST_FRAMES-$TEST_FRAMES}"
           node tools/web-test.mjs "$OUT/$NAME.wasm" ;;
    run)   echo "open http://localhost:8000/?game=$NAME   (Ctrl-C to stop)"
           python3 -m http.server 8000 --bind 0.0.0.0 --directory "$OUT" ;;
esac ;;
```

`-zstack-size=131072` gives the program a stack of 128 KiB, a console's. The program,
the page (`index.html`, `ps2.js`, `player.js`) and the assets land in
`target/web/<debug or release>/`. A test runs the program under Node (a program that
runs web code without a browser); a run serves the folder on port 8000 until you press
Ctrl-C.

**The console.** Four steps, as the script's own comment has them:

From `x`, lines 283-284:

```sh
# 1. Rust → static library for the PS2's CPU. 2. PS2 toolchain links it with PS2SDK.
# 3. Patch float compares, reject instructions the PS2 lacks. 4. Check the size budget.
```

![From Rust source to a program for the console: cargo builds a static library, the PS2 toolchain in Docker links it with PS2SDK, a fix-up script rewrites instructions, a size check, then the program](images/console-build.svg)
*The console build. Step 2 runs inside Docker, a tool that keeps the PlayStation 2's
compiler in a box of its own.*

The result is `target/ps2/<debug or release>/<game>.elf`, with the assets and the sound
driver `audsrv.irx` beside it. `--test` and `--run` send it to a console over the
network (`PS2HOSTNAME` is the console's address); `--iso` makes a
[disc image](disc-images.md) instead. What each step is for is told in
[How Bevy runs on a PS2](bevy-on-ps2.md); what to install is in
[Getting started](getting-started.md#what-you-need). The console build was not run for
this chapter (the machine it was written on has neither Docker nor a console): what is
said about it here is read from `x`.

### Settings and defaults

| Option | Platforms | What it does |
|---|---|---|
| (none) | all | A debug build: overflow checks and debug assertions stay in |
| `--release` | all | The release build: smaller and faster, without those checks |
| `--run` | all | Builds, then starts it: a window, a page on `http://localhost:8000/`, the console |
| `--test` | all | Builds, runs the game's checks, exits with their result (0 is a pass) |
| `--iso` | ps2 | Also makes a [disc image](disc-images.md) |
| `--report` | all | Lists what the build holds against a PS2's budgets ([Performance](performance.md#the-build-report)) |
| `--features=<list>` | all | Cargo features for this build |
| `--opt=<setting>` | ps2, with `--release` | Another compiler setting ([Build settings](build-settings.md)) |

Where each build ends up is in
[Getting started: the six modes](getting-started.md#the-six-modes); every option, key
and variable is in [Settings](settings.md).

### Try changing

Each of these was typed for this chapter on a PC, except where the row says "read".

| Change | What you see | What the checks report |
|---|---|---|
| `./x pc quads --release --test` | The program's lines, then `pc-test: PASS quads` | `7 passed, 0 failed`, `PS2TEST status=0` |
| `./x web quads --release --test` | The same lines, then `web-test: PASS quads.wasm` | the same seven, the same checksum `0x3d83e41d` |
| `./x pc quads --relaese` (a misspelt option) | The list of commands from the top of `x`, and nothing is built | none; the exit status is 64 |
| `./x pc nosuch` | `no such game: nosuch (have: …)` with the name of every game | none; 64 |
| `./x pc quads --opt=size` | `--opt is for console builds: PC and web builds always use the workspace's opt-level 2 (docs/build-settings.md)` | none; 64 |
| `./x pc quads --release --iso` | The game is built and nothing else happens: no image, no line about one | none |
| `./x pc quads --test --run` | The last one given wins: the window opens | none: a run does not stop at the verdict |
| `./x ps2 quads` on a machine without Docker (read: the check in `x`) | `Docker is not installed: the PS2 link step runs in a Docker image (see docs/getting-started.md)`, before anything is compiled | none; 69 |

### Common mistakes

- **`no such game`:** the name is a folder of `games/` or `examples/`, not a file. A
  game outside the repository is given by its path ([A game in its own
  repository](own-repository.md)).
- **A test's output piped into another program (`… --test | grep ok`) waits up to a
  minute after the verdict:** a game that goes on after its checks is left running
  until the test runner's 60 seconds are over, and it holds the pipe open. Without a
  pipe the command returns at the verdict. Write the output to a file instead.
- **A debug build is slow, or stops with "attempt to add with overflow":** that is the
  debug mode doing its job. Play the release build; fix what the debug build finds.
- **The page shows an old game:** the browser kept the last program. Reload the page
  without its cache.

## Seeing the picture

- **PS2:** the TV.
- **PC:** `./x pc quads --run` opens [a window](#a-window-on-the-pc-build).
- **Web:** `./x web quads --run`, then open `http://<machine>:8000/?game=quads`. The
  page shows the picture and, beside it, what the game prints. A gamepad works too.
- **No display at all** (a server, a terminal over the network): `PS2_DUMP=frame.ppm`
  writes the current picture to a file every frame, and with `PS2_DUMP_FRAME=150` only
  that frame. The picture of the PC build at the top of this chapter was made that way.
  A `.ppm` file is a plain picture format most viewers open.

On a PC and on the web the keyboard and the mouse stand in for the controller, with one
fixed layout for every game: see [Input: keyboard and mouse](input.md#keyboard-and-mouse).

## A window on the PC build

`./x pc <game> --run` opens a window that stands in for the TV and the controller: the
picture at a TV's shape, the game's sound from the speakers, and the keyboard and mouse
as the controller in port 1. You want it to play your game without a console. The game
in it is the same one the tests run, frame for frame and pixel for pixel: the window
only shows what the game drew.

```sh
./x pc rally --run
```

`--run` builds the game with the `window` cargo feature of `bevy_ps2` (a *cargo
feature* is a named part of a crate that is compiled only when asked for), which
`--test` and a plain build leave out. A game built on `Ps2Plugin` needs nothing else:
the plugin sets the window up. A program without the plugin says so itself, in the
three lines that start it on a PC:

From `examples/gamepad/src/main.rs`, lines 2-8:

```rust
fn main() {
    // There is no Ps2Plugin here to do it: the PC's stand-in for the TV, which paces the
    // frames and, in a window (`./x pc gamepad --run`), shows them and reads the keyboard
    // and the mouse.
    bevy_ps2::desktop::install();
    gamepad::ps2_main();
}
```

`desktop::install()` puts the PC's "TV" in place: from then on every wait for the next
frame goes through it. Without the `window` feature that wait is only a pause of 20 ms
(PAL) or 16.7 ms (NTSC); with it, the frame is also shown, the keys are read and the
sound is played. Calling it twice changes nothing.

When the window opens, the terminal prints the keys in one line (the layout itself is
in [Input](input.md#keyboard-and-mouse)). The window opens at 960 × 720, or 1280 × 720
for a game that draws for a wide TV; resize it as you like, the picture keeps its shape
between black bars. Click in it and the mouse is the game's right stick; Escape gives
the mouse back, and Escape again (or closing the window) ends the game. A game that
plays by itself in its test waits for you here; F1 starts it again playing by itself
([Input](input/more.md#games-that-play-by-themselves)). When the window closes, one
line says how many frames it showed and how much sound went to the sound device.

### Does it run evenly?

A game is drawn 50 times a second (PAL) and most computer screens show 60 pictures a
second. The two do not divide: every fifth picture stays for two refreshes of the screen, the
others for one, ten small steps a second. You see it when the camera turns: a slow, regular
unevenness, with nothing wrong in the game. **On a console it is not there**, because a PAL
TV shows 50. To see your game without it on a 60 Hz screen, let it run at 60:

```sh
PS2_REGION=ntsc ./x pc rally --release --run
```

That is also what a player with an NTSC console sees: 448 lines instead of 512, and 16.7 ms
for a frame instead of 20. A game that chose its [region](display.md#pal-or-ntsc) keeps it.

Other stutter in the window is a frame that came late, and `PS2_PACE` finds it:

```sh
PS2_PACE=/tmp/pace.txt ./x pc rally --release --run
```

When the window closes, the file has a line for every frame, in microseconds: how long since
the picture before (`period`; 20,000 is right), the game's own work with its drawing
(`game`), the wait for the frame's time (`sleep`) and how much later than asked the machine
came back from it (`over`). A long `game` is the game's, or a build without `--release`: the PC
draws every pixel on its processor. A long `over` is a busy computer.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| Escape | | Gives the mouse back; again, closes the window |
| F1 | | The game starts again playing by itself, as its test does; again, for the player |
| `PS2_WINDOW_FRAMES` | not set | Closes the window after that many frames |
| `PS2_DUMP`, `PS2_DUMP_FRAME` | not set | Writes each frame's picture, or one frame's, to a `.ppm` file; with or without a window |
| `PS2_AUDIO_DUMP` | not set | Writes the game's sound to a `.wav` file; with or without a window |
| `PS2_PACE` | not set | Writes how long every frame took to that file ([above](#does-it-run-evenly)); with or without a window |
| `PS2_ASPECT=wide` | the game's | A 16:9 window ([Display options](display.md#a-wide-screen)) |
| `PS2_SELF_PLAY=1` | not set | The game plays by itself from the start; F1 sets it |

### Try changing

Each row but the last is a run made for this chapter, on macOS.

| Change | What you see | What the checks report |
|---|---|---|
| `PS2_WINDOW_FRAMES=100 ./x pc quads --release --run` | The window opens, the terminal prints the line of keys, and after 100 frames the window closes with `window: 100 frames presented of 100 run; sound: 46592 samples to the device of 48064 mixed, 0 underruns` | `quads` prints its 7 checks in a window too: all pass |
| `PS2_WINDOW_FRAMES=abc` | The window stays open: what is not a number is not a limit | none |
| `PS2_SELF_PLAY=1` as well | One more line: `quads plays by itself (F1: start again for the player)` | the same 7 |
| `PS2_ASPECT=wide` as well | A window at 16:9; `quads` is 2D, so its rectangles are shown a third wider | the same 7: the frame buffer has not changed |
| `PS2_DUMP=frame.ppm PS2_DUMP_FRAME=50` as well | `frame.ppm` appears in `target/pc/release/quads/`, the folder a run starts the game in | none |
| `./x pc gamepad --release --run` | A program without the plugin opens its window too, because its `main` calls `desktop::install()` | its 4 checks pass |
| A machine without a display (read: `run` in `crates/bevy_ps2/src/desktop/window.rs`) | `no window (…): the game runs without one` | as in a test |

### Common mistakes

- **The mouse does nothing:** click in the window first. Until then the mouse is your
  desktop's.
- **The camera stops turning when the pointer reaches the screen's edge:** the window
  cannot hold the pointer. Press Escape, move the pointer back to the middle, click
  again.
- **A gamepad is plugged in and nothing happens:** the window does not read gamepads
  yet. The web page does.
- **The game sits on its title screen:** it plays by itself only in its test. Press a
  key, or F1 to watch it play.
- **`no window (…): the game runs without one`:** there is no display (a server, a
  terminal over the network). The game still runs; write its picture to a file with
  `PS2_DUMP`.
- **On Linux the build fails in the window's or the sound's crate:** the system
  packages listed in [Getting started](getting-started.md#what-you-need) are missing.

### Used in

Every example in which `desktop::install` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gamepad`](input.md#the-gamepad-example) | `desktop::install` at `examples/gamepad/src/main.rs` line 6 | A program without `Ps2Plugin`: its PC `main` installs the stand-in for the TV itself, and so gets the window with `--run` |

Every example built on `Ps2Plugin` opens in a window with `--run` and names nothing for
it; [`rally`](examples/rally.md) is the one the book opens first.

### What it costs

- Console status: **not for the console.** The `window` feature's code is for PC builds
  only; it adds nothing to a console program or a web program, and tests run without it.
- It runs on macOS and Linux; on Linux it needs a few system packages.
- It is as fast as the PC, not the console: it says nothing about speed.
- There is no memory card: saves go to a folder ([Saves](saves.md)).
- A second or two of sound may stutter if the machine is busy, where a console would
  drop a frame instead. What the window and the sound device need of the PC's memory is
  not counted as the game's.

## What is the same everywhere

The promise rests on limits that the PC and web builds keep although their machines
have no need of them. *Heap* is the memory a running program asks for piece by piece;
the *stack* is the memory its function calls use; *video memory* is the graphics chip's
own, where the screen and every texture live.

| Rule | PS2 | PC and web |
|---|---|---|
| **Game code** | one `no_std` library, no platform-specific code | the same library, unchanged |
| **Heap** | 26 MiB (`ps2_rt::heap::LIMIT`), enforced by the allocator | the same number, the same allocator check, the same failure |
| **Stack** | 128 KiB (PS2SDK) | 128 KiB on the web; 256 KiB on a 64-bit PC, where pointers are twice the size |
| **Video memory** | 4 MB in the graphics chip; two screen buffers leave about 1.5 MB for textures (0.9 MB in a 3D game, whose depth buffer takes 640 KB) | 4 MB in the software model of the chip, separate from the heap; the same allocator, the same panic when it is full (more only when asked for: see below) |
| **Drawing** | packets to the graphics chip | the same packets to the software model; anything the model does not implement panics instead of being ignored |
| **Frame rate** | 50 Hz (PAL) or 60 Hz (NTSC), one update per vertical blank; the console's own standard unless the game chooses ([Display options](display.md)) | the same; PAL by default, `PS2_REGION=ntsc` on a PC; a game's own choice wins |
| **Game clock** | CPU cycle counter; with `Clock::Frame`, one TV frame per update | advances exactly one TV frame per frame, however fast the machine is; with `Clock::Frame` to the nanosecond, so a run repeats exactly |
| **Picture shape** | 4:3, or drawn for a TV set to 16:9 (`Aspect::Wide`): the same frame buffer | the same frame buffer; the window and the page show it at the shape the game draws for |
| **Sound** | mixed in software, played by the sound chip | the same mixer and samples; played by the browser, or by the PC's sound device when the game runs in a window (and written to a WAV file if asked) |
| **Controller** | ports 1 and 2 | keyboard and mouse imitating the controller (web and the PC's window) or gamepad (web; a second gamepad is port 2), presented through the same API with the same buttons and sticks |
| **Debug mode** | overflow checks, debug assertions, light optimisation | the same profile |
| **Tests** | `PS2TEST status=N` over ps2link, the network link to the console | the same line on stdout / the browser console |

The memory budget of a PS2's 32 MiB:

```text
1 MiB kernel + up to 4 MiB program + 1 MiB stack and margin + 26 MiB heap
```

`./x ps2` fails the build if the program is over its 4 MiB; the allocator enforces the
26 MiB on all platforms. What a game sees when it runs out is in
[Troubleshooting: crash screens](troubleshooting.md#crash-screens); how the software
model of the graphics chip is kept honest is in
[One game, three platforms](inside/three-platforms.md), the chapter on how this works
inside.

## More memory than a PS2 has

A PC or web build keeps a PlayStation 2's limits: 32 MB of memory and 4 MB of video
memory. For experiments while developing (a level before its textures have been cut
down, say) both can be raised on purpose. It is off unless you ask, the console build
ignores all of it, and what fits then says nothing about a console.

```sh
PS2_RAM_MB=64 PS2_VRAM_MB=8 ./x pc quads --release --test
```

```text
RAM limit set to 64 MB (a PS2 has 32): what fits now may not fit on the console
quads
Video memory set to 8 MB (a PS2 has 4): what fits now may not fit on the console
…
7 passed, 0 failed
```

Each of the two lines is printed by any game started with something other than a PS2's
size. On the web the same two numbers go in the page's address:
`http://localhost:8000/?game=quads&ram=64&vram=8`.

**`PS2_RAM_MB`** is the pretended machine's whole memory in megabytes; the heap gets all
of it but the 6 MiB of the budget above (kernel, program, stack). Values below 32 count
as 32 and values above 1024 as 1024.

### More video memory than a PS2 has, for experiments

**`PS2_VRAM_MB`** is all of video memory in whole megabytes, from 4 (a PS2's, the
default) to 64. `Display::free_texture_kb()` then reports the larger space and
`Display::video_memory_kb()` the size in force. Anything outside 4 to 64, or not a
number, is refused with a line that says so, and the program runs with 4 MB. The extra
memory is not taken from the game's heap.

**It is not a console, and not one that could exist.** The graphics chip's registers
name a texture's place in 14 bits of 256-byte blocks, and a screen or depth buffer's in
9 bits of 8 KB pages: 4 MB exactly, both, with no bit to spare. 4 MB is therefore the
most a real chip's registers can address. Past that, the software model reads the rest
of a texture's address from bits that a console ignores (the unused top of a register
write in a packet). So:

- with 4 MB, the default, nothing differs: the same packets, the same picture;
- the screen buffers and the depth buffer stay inside the first 4 MB, where they are on
  a console, and textures fill the rest of it first; only a texture that no longer fits
  there goes past 4 MB. With more than 4 MB the depth buffer's 640 KB are kept free from
  the start, also in a 2D game;
- a texture lies wholly in the first 4 MB or wholly past them, so the last free piece
  of the first 4 MB can stay unused while a large texture goes past it;
- the console build ignores all of this: it has the chip's 4 MB.

The 64 MB are no hardware number either: room enough for experiments, and small enough
for a browser.

### A game's own sizes

So that you need not type them each time, a game can name both sizes in its
`Cargo.toml`, with the keys `ram_mb` and `vram_mb`:

From `examples/bigvram/Cargo.toml`, lines 9-13:

```toml
# The size this example is for: twice a PS2's video memory, on a PC and the web
# (docs/PLATFORMS.md). `PS2_VRAM_MB=4` or `?vram=4` runs it as a PS2 would; the console
# build is a PS2 whatever this says.
[package.metadata.ps2]
vram_mb = 8
```

`./x pc bigvram --run` and `--test` then start it with 8 MB (as `PS2_VRAM_MB`; a
variable already set in the environment wins, so `PS2_VRAM_MB=4 ./x pc bigvram --test`
is a PS2's again). `./x web` writes the sizes to `<game>.memory.json` beside the
program: the page starts the game with them unless its address says `?ram=` or `?vram=`,
and `./x web <game> --test` uses them too, unless the environment names others.
`./x ps2` ignores them and says so in one line.

The example reads the size in force and chooses what to load by it:

From `examples/bigvram/src/lib.rs`, lines 95-99:

```rust
let total = display.video_memory_kb();
let free_before = display.free_texture_kb();
// Which mode this run is in. More than a PS2's memory but not enough for the seventeen
// textures (5 to 7 MB) is neither: say so and load the few.
let count = if total >= 2 * PS2_KB { MANY } else { FEW };
```

![Seventeen framed tiles in two rows, each its own colour, and a pink ball below](images/examples/bigvram.png)
*`bigvram` with its own 8 MB: seventeen textures, over 4 MB of them.*

![Three framed green tiles in a row under the words 4 MB VIDEO MEMORY: 3 TEXTURES, and a green ball below](images/platforms/bigvram-4mb.png)
*The same example with `vram_mb = 4` in its `Cargo.toml`: a PS2's video memory, three
textures.*

[The `bigvram` example](measuring/time-and-memory.md#the-bigvram-example) is walked through in the
chapter on the measuring examples.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `PS2_RAM_MB` (PC), `?ram=` (web) | 32, or the game's `ram_mb` | The pretended machine's whole memory in megabytes, 32 to 1024 |
| `PS2_VRAM_MB` (PC), `?vram=` (web) | 4, or the game's `vram_mb` | All of video memory in whole megabytes, 4 to 64 |
| `ram_mb`, `vram_mb` under `[package.metadata.ps2]` | 32, 4 | The game's own sizes; a variable or an address option wins |
| `Display::video_memory_kb()` | 4096 | The size in force |
| `Display::free_texture_kb()` | | What is free for textures: more with more video memory |

### Try changing

Each row is a run made for this chapter.

| Change | What you see | What the checks report |
|---|---|---|
| `PS2_RAM_MB=64 PS2_VRAM_MB=8` in front of `./x pc quads --release --test`, or of `./x web quads --release --test` | The two lines `RAM limit set to 64 MB …` and `Video memory set to 8 MB …`; the picture and its checksum `0x3d83e41d` are unchanged | all 7 checks still pass |
| `PS2_VRAM_MB=2`, or `100` | `video memory cannot be 2 MB: whole megabytes from 4 (a PS2's) to 64. Staying at 4 MB` | all 7 checks still pass |
| `PS2_VRAM_MB=abc` | `PS2_VRAM_MB=abc is not a number of megabytes: whole megabytes from 4 (a PS2's) to 64. Staying at 4 MB` | all 7 checks still pass |
| `PS2_RAM_MB=8`, or `abc` | Nothing: no line at all, and a PS2's 32 MB | all 7 checks still pass |
| `PS2_RAM_MB=5000` | `RAM limit set to 1024 MB (a PS2 has 32): what fits now may not fit on the console` | all 7 checks still pass |
| Add `[package.metadata.ps2]` with `ram_mb = 64` to a copy of `quads` | The `RAM limit set to 64 MB` line, with no variable typed | all 7 checks still pass |
| The same with `ram_mb = "64"` and `vram_mb = 8.5` | No line: neither is a whole number, so `./x` takes both as not set | all 7 checks still pass |
| `PS2_VRAM_MB=4 ./x pc bigvram --release --test` | `mode: a PS2's 4 MB of video memory (1520 KB free for textures)` and `3 textures loaded, 577 KB of them`, where its own 8 MB gave `4976 KB free` and `17 textures loaded, 4161 KB of them` | `9 passed, 0 failed` both ways: the example checks whichever case it is in |
| `PS2_VRAM_MB=6` on `bigvram` | `(the large set of textures needs 8 MB: loading the small one)`, and 2928 KB free | `9 passed, 0 failed` |

On the web, `./x web bigvram` writes `{"ram_mb": 0, "vram_mb": 8}` to
`bigvram.memory.json` (0 stands for "a PS2's"), and `./x web bigvram --release --test`
reports the same 17 textures and the same checksum as the PC.

### Common mistakes

- **"It fits on my PC" with `ram_mb` or `vram_mb` set:** it proves nothing about a
  console. Before a console run, try `PS2_RAM_MB=32 PS2_VRAM_MB=4`.
- **`PS2_RAM_MB=abc` or `PS2_RAM_MB=16` and no message:** the memory variable does not
  complain: what is not a number is ignored and what is below 32 counts as 32. Only the
  video memory variable prints a refusal.
- **`vram_mb = 8.5` or `vram_mb = "8"` in the `Cargo.toml`:** `./x` reads whole numbers
  only (`tomln` in `x`) and takes anything else as not set.
- **The keys under the wrong heading:** they belong under `[package.metadata.ps2]`,
  not under `[package]`.

### Used in

Every example in which `"vram_mb"`, `"ram_mb"` or `.video_memory_kb` is found (looked for
by `tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) | `.video_memory_kb` at `examples/bigvram/src/lib.rs` line 95 | Reads the size in force and loads seventeen textures with 8 MB or more, three with less; its `Cargo.toml` asks for `vram_mb = 8` |

### What it costs

- Console status: **not for the console**, by its nature: there it is always 32 MB and
  4 MB, and `./x ps2` says so in one line. What was checked on a PC and the web is that
  a build with nothing set is unchanged.
- A game that sets `ram_mb` or `vram_mb` no longer proves that it fits a console.
- The extra video memory is not taken from the game's heap; it is the PC's or the
  browser's own memory.

## Regions, the clock and wide screen

A game can choose its TV standard, its clock and the shape of its picture with
[`DisplaySettings`](reference.md#displaysettings); [Display options](display.md) is the
chapter. Its example passed on a console at 50 Hz; nobody has watched it on a TV. In short:

- **Regions.** PAL is 640x512 at 50 Hz, NTSC 640x448 at 60 Hz. Left open, the console's
  own (PC and web: PAL; `PS2_REGION=ntsc` on a PC). Chosen by the game, the same on
  every platform.
- **The clock.** `Clock::Real`, the default: real time on the console; on a PC and the
  web one TV frame per update, read at a moment that depends on the machine, so the
  last digits of `delta_secs()` differ from run to run. `Clock::Frame`: exactly one TV
  frame per update on all three, the same numbers in every run; a late frame on the
  console slows the game instead of making it jump. `PS2_CLOCK=frame` tries it on a PC
  without changing the game.
- **Wide screen.** `Aspect::Wide` draws for a TV set to 16:9: the same 640-wide frame
  buffer, a 3D camera that sees a third more to the sides, 2D unchanged (and so shown a
  third wider). The PC's window opens at 16:9 and the web page's canvas takes that
  shape. `PS2_ASPECT=wide` tries it on a PC.

The three variables, tried on `quads` (each row is a run of
`<variable> ./x pc quads --release --test`):

| Change | What you see | What the checks report |
|---|---|---|
| `PS2_REGION=ntsc` | `period 16666 us (60 Hz)` where it was `20000 us (50 Hz)`; frame 150 comes at `Time 2.501 s`, not 3.002; the picture is 640x448 and its checksum another (`0xaf97683e`) | `6 passed, 0 failed`: the check against the reference picture is for PAL and is left out |
| `PS2_REGION=pal`, or any other word | Nothing changes: only `ntsc` is looked for | all 7 checks still pass |
| `PS2_CLOCK=frame` | `Time 3.000 s` at frame 150, in every run, where the real clock said 3.002 or 3.001 | all 7 checks still pass |
| `PS2_CLOCK=foo` | `PS2_CLOCK=foo is neither frame nor real: ignored` | all 7 checks still pass |
| `PS2_ASPECT=wide` | Nothing in a test: `quads` is 2D, and the frame buffer and its checksum `0x3d83e41d` stay the same. In a window it would be shown a third wider | all 7 checks still pass |
| `PS2_ASPECT=foo` | `PS2_ASPECT=foo is neither wide nor standard: ignored` | all 7 checks still pass |

More rows of this kind, on a 3D example, are in
[Display options](display.md#try-changing).

## What is not the same, and cannot be promised

- **Speed.** A PC is far faster than a 294 MHz PS2. A game can hold 50 Hz on a PC and miss it
  on the console. `FrameStats::work_micros` is only meaningful on the PS2; measure there.
- **Float results.** The PS2's FPU (the part of its processor that does maths on
  numbers with a fraction) is not IEEE 754, the standard a PC follows: results can
  differ in the last bit, and overflow or division by zero clamp instead of producing
  infinity or NaN. Game logic that depends on exact float equality across platforms can
  diverge. 3D positions go through float maths too: the `cubes` example comes out
  identical on all platforms, but another scene could differ by a pixel along an edge.
- **Pointer size on a PC.** A 64-bit PC stores pointers and `usize` in 8 bytes, the PS2 in 4.
  The same data therefore takes *more* heap on a PC, so the PC is stricter than the console,
  never more lenient. The web build has 4-byte pointers like the PS2 and is the closer match.
- **Textured triangles.** The software chip draws rectangles and sprites exactly as the
  console does, including textured, enlarged, tinted and half-transparent ones, and
  colour-shaded (Gouraud) triangles too: their checksums are identical. Textured triangles
  cover exactly the same pixels and pick their texels with the console's own arithmetic,
  measured on a console: the 32 pictures of `examples/texels` come out identical. Three things
  are left: the last bit of a texture gradient is wrong in about one triangle in twenty; where
  a triangle's texture coordinates are zero or below, many of them are 1/64 of a texel too
  low; and depth across a triangle has not been measured against a console yet. Examples with
  textured meshes therefore have tolerant checks and no reference checksum.
- **Blend modes.** Ordinary transparency is drawn by the software chip exactly as the console
  draws it (measured). So are the other two modes, `Blend::Add` and `Blend::Subtract`: the
  formula `((A - B) * C >> 7) + D`, the rounding of its product, and where a result above 255
  or below 0 stops. `examples/blends` tried 7,168 mixtures of colour and alpha on a console on
  28 December 2026, and not one came out differently ([how it was
  measured](effects/blend-modes.md#what-was-measured)).
- **Fog.** The model's fog is **not** the console's to the last step of colour: the pictures
  of `examples/fog` and `examples/mist` have other checksums there, though every check of a
  colour passes within 3 steps of 255. How the chip works fog out has not been measured
  ([what fog costs](effects/fog.md#what-fog-costs)).
- **Smooth (bilinear) textures are not offered**, on any platform. The software chip has the
  formula, and `examples/bilin` found it right on a console, at every pixel of 51 probes; but
  nothing in the engine turns it on. Offering it is a decision still to be made
  ([Roadmap](ROADMAP.md#the-picture)).
- **Files.** `host:` works everywhere for reading: over the network on a console, from the run
  folder on a PC, and on the web for the files in the example's `assets/` folder, which the
  page loads before the game starts. Writing works on the console and the PC only. Memory
  card, USB and disc paths exist on the console only and report an error elsewhere
  ([Files](assets/files.md)).
- **A PC's window.** The window is a TV and a controller, not a console: see
  [what it costs](#what-it-costs) above.
- **Programs with their own endless loop.** A web page cannot block, so on the web only games
  built on `Ps2Plugin` (or programs that run to completion) work. They all work on PC and PS2.

So the promise is about *correctness and limits*, not timing: a game that stays inside the
rules on the PC or web does not run out of memory, stack or video memory on the console and
draws the same rectangles. Whether it is fast enough is something only the console can say,
which is why every milestone is still tested there.

## Related chapters

- [Getting started](getting-started.md): what to install, and a first run on each
  platform.
- [Input](input.md#keyboard-and-mouse): the fixed keys of the window and the web page.
- [Display options](display.md): PAL and NTSC, the frame clock, a wide picture.
- [Testing a game](testing.md): how tests are run on each platform.
- [Performance](performance.md): the budgets in practice.
- [Disc images and OPL](disc-images.md): a whole game in one file for a console.
- [Settings and environment variables](settings.md): every switch in one place.
- [One game, three platforms](inside/three-platforms.md): how the PC and the browser
  imitate the console, inside.
- Back to the [index](README.md).
