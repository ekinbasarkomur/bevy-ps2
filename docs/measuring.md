# The measuring examples

Eleven small programs that each put one question to the machine and print or draw the
answer: how long does a frame of Bevy take, what does the vector unit really compute,
which point of a texture does the graphics chip pick for a pixel, does a stuck program
lock up the console. None of them is a game. They are how this engine knows what it
knows about the PlayStation 2.

## Why measure at all

A game for this engine is written and tested on a PC, and runs on a console that is
nothing like a PC. Three things cannot be known from the PC:

- **Time.** The console's main processor runs at 294 MHz with small caches. A PC is so
  much faster that a time printed there says nothing; the PC and web builds even hold
  the clock to one TV frame per frame, so that a game behaves as it would on a console
  that keeps its frame rate. Only a console can say what a frame costs.
- **The graphics chip's arithmetic.** On a PC and on the web, pictures are drawn by a
  *software model* of the console's graphics chip (`crates/ps2-softgs`): a program that
  does what the chip does, pixel for pixel. How the chip rounds a colour or picks a
  point of a texture is written in no manual. The rule of this project is that such
  arithmetic is **measured on a console first** and only then built into the model. The
  measuring programs here are those measurements.
- **The console's own behaviour**: its threads, its loader, what happens when a program
  hangs.

So each program here is run on a console once (or again after a change), and what it
found is written down: in the model, in a checksum that every platform must then
reproduce, or in a table of costs. On a PC the same program still runs, and its checks
still pass, but there it proves less: usually only that the program itself is sound.
Each section says what a PC run shows and what only a console run shows.

Numbers in this chapter come from two places, and each is marked. **Console numbers**
are from runs on a real PlayStation 2 that the repository recorded (the changelog, the
[Performance](performance.md) page); they are quoted as they were written down.
**PC numbers** were taken for this chapter from `./x pc <name> --release --test`; they
show what the output looks like and nothing about speed.

## Which program answers which question

| The question | Program | What a console said so far |
|---|---|---|
| What does Bevy's `App` and ECS cost, in time and memory? | [`ecs-bench`](measuring/time-and-memory.md#the-ecs-bench-example) | An empty frame is 264 µs; 5000 moving entities 1,128 µs |
| What does a 3D scene of so many meshes cost, and where does the frame's time go? | [`stress`](measuring/time-and-memory.md#the-stress-example) | 16 cubes 2.5 ms of work a frame, 64 cubes 5.2 ms |
| Does the engine hold textures past a PS2's 4 MB, on a PC and the web? | [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) | There it is the 4 MB case, and passed with the same picture as a PC with 4 MB |
| Does drawing work at all, and is the picture exactly the console's? | [`triangle`](measuring/pictures.md#the-triangle-example) | Checksum `0x22115fbb`, now the same everywhere |
| Do the vector unit's programs compute what their Rust twins compute? | [`vu1test`](measuring/pictures.md#the-vu1test-example) | Bit for bit, for all four programs |
| How does the chip step colours across a triangle? | [`shades`](measuring/pictures.md#the-shades-example) | 52 pictures, all reproduced exactly by the model |
| Which point of a texture does each pixel take? | [`texels`](measuring/pictures.md#the-texels-example) | 32 pictures and 14 probe sets, the 32 reproduced exactly |
| Does the chip blend as its documentation says? | [`blends`](measuring/pictures.md#the-blends-example) | Yes: none of 7,168 cells differs |
| How does the chip smooth a texture (bilinear filtering)? | [`bilin`](measuring/pictures.md#the-bilin-example) | Four texels, weights of 4 bits, two steps: no pixel of 51 probes differs from the formula |
| Which threads are alive, at which priority? | [`threads`](#the-threads-example) | ps2link's thread is at priority 20 |
| Can a program that hangs lock up the console? | [`spin`](#the-spin-example) | No: the console can still be reset over the network |

The chapter has three parts, each of which can be read alone:
[Time and memory](measuring/time-and-memory.md#time-and-memory-ecs-bench-stress-and-bigvram),
[The picture, pixel for pixel](measuring/pictures.md#the-picture-pixel-for-pixel-triangle-vu1test-shades-texels-blends-and-bilin)
and [The console itself](#the-console-itself-threads-and-spin).

### How every one of them is run and read

All eleven are run the same way as any example, and end the same way:

```sh
./x pc  triangle --test            # on this machine, through the software model
./x web triangle --test            # the same in WebAssembly, under Node
./x ps2 triangle --release --test  # on the console (needs PS2HOSTNAME)
```

The last line a program prints is `PS2TEST status=N`, with N the number of checks that
failed; the runner stops there and exits with N
([the protocol](testing.md#the-protocol)). The lines above it are the measurement.
Several of the programs also write files to the development machine through `host:`
([Files on the development machine](assets/files.md#files-on-the-development-machine)):
pictures as raw bytes, and a text list of what each picture holds. Where those land:

| Run | Where `host:` files land |
|---|---|
| `./x ps2 <name> --release --test` | beside the program, in `target/ps2/release/` |
| `./x pc <name> --run` | `target/pc/debug/<name>/` (`target/pc/release/<name>/` with `--release`) |
| `./x pc <name> --test` | a temporary folder that the runner deletes: the files are checked, not kept |
| `./x web <name> --test` and a web page | not into files: a web build keeps what a game writes in the page's own storage, which is meant for saves and holds a few megabytes in a browser (`web/ps2.js`) |

A raw picture is the whole screen, 640 pixels a row, four bytes a pixel (red, green,
blue, alpha), with no header. Eight of the eleven are written without Bevy, straight on
the two lowest crates (`ps2-rt`, the runtime, and `ps2-gs`, the graphics chip's
commands), so that nothing stands between the program and the thing it measures. Those
eight open no window with `./x pc <name> --run`: they print, write their files and end.

## The console itself: `threads` and `spin`

Two tiny programs about the machine under every game, written for one question each
when the first tests on a console kept getting stuck. A program on a console is started
over the network by a loader, *ps2link*, which stays in memory so that the development
machine can reset the console and start the next program. If a program hangs and the
loader no longer gets a turn, the console must be reset by hand, and an unattended run
of many tests stops at the first one that hangs. `threads` found out why that happened;
`spin` proves it no longer does. Neither draws, and on a PC and the web both do almost
nothing: they are programs for the console.

### The `threads` example

#### What it shows

A diagnostic: it lists the threads alive on the console and the priority of each. A
*thread* is one strand of work that the console's kernel switches between; the kernel
always runs the most urgent one that is ready (priority 1 is the most urgent, 127 the
least) and does not take turns between priorities. So a program that never sleeps
starves every thread less urgent than itself. The list shows where ps2link's thread
stands, and so where a program must stand to stay below it. It has no picture.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc threads --run` |
| In a browser | `./x web threads --run` |
| On a console | `./x ps2 threads --release --run` |
| Its checks | `./x pc threads --test`, `./x web threads --test`, `./x ps2 threads --release --test` |

#### Reading the output

On a PC and the web it prints `threads` and `PS2TEST status=0`: there is nothing to
list. On a console it prints a line for every thread that exists, in this form (from
the `println!` in the source; the repository holds no saved output of a console run):

```text
thread  N (this program) status 0x.. priority  .. (initial  ..) entry 0x........ stack .. KB
```

`priority` is what the thread has now and `initial` what it was made with; `entry` is
the address its code starts at, `stack` its stack size. What the run found is written
down in the runtime: ps2link's thread is at priority 20, and a program starts at 1,
far above it.

From `crates/ps2-rt/src/platform.rs`, lines 15-21:

```rust
    /// The priority programs run at (1 is the most urgent, 127 the least).
    ///
    /// A program starts at priority 1. ps2link, which stays in memory so the console can be
    /// reset over the network, has its thread at priority 20: a program that loops without
    /// sleeping would starve it, and the console could then only be reset by hand. Running
    /// below ps2link means it can always interrupt us, whatever our code is doing.
    pub const PRIORITY: i32 = 64;
```

Since then the runtime moves every program to priority 64 before `main` starts
(changelog, version 0.8.0).

#### Controls

None: it prints its lines and ends.

#### Its assets

None.

#### A tour of the source

One file, `examples/threads/src/lib.rs`, 33 lines, and it uses only the runtime crate
and the kernel's own calls.

From `examples/threads/src/lib.rs`, lines 11-19:

```rust
fn main() {
    println!("threads");
    #[cfg(target_arch = "mips64")]
    unsafe {
        use ps2_sys::kernel::{GetThreadId, ReferThreadStatus, ThreadStatus};
        let me = GetThreadId();
        for id in 0..256 {
            let mut status: ThreadStatus = core::mem::zeroed();
            if ReferThreadStatus(id, &mut status) >= 0 && status.status != 0 {
```

- `#[cfg(target_arch = "mips64")]` keeps the block for the console's build alone.
- `ps2_sys::kernel` is the crate of the kernel's calls as they are, which is why the
  block is `unsafe`: a game never needs it.
- `GetThreadId()` is this program's own thread, so that its line can be marked.
- The kernel has no call that lists threads, so the loop asks about every number from
  0 to 255 with `ReferThreadStatus` and prints those that answer and are alive.

The program ends with `ps2_rt::test::finish(0)`: it prints `PS2TEST status=0` and
stops. It has no `Checks`, because it judges nothing: a person reads the list.

#### What it checks

No named checks. None: it lists the threads and reports success. A run "passes" when
the program got as far as its last line. What the list means is for the reader.

#### Ideas to change

| Change | What happens |
|---|---|
| Report a failure: `ps2_rt::test::finish(1);` | `PS2TEST status=1` and the runner says `FAIL status=1`. The number after `status=` is all a runner knows of a program |
| Ask about fewer numbers: `for id in 0..16` | By reading `main`: on a console only threads with a number under 16 are listed. On a PC nothing changes; the loop is not compiled there |
| Delete the last line, `ps2_rt::test::finish(0);` | By reading `tools/pc-test`: `main` returns without a result line, and the runner reports `TIMEOUT or crash before a result` (the same happened with `spin` below) |

#### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2. Files: `examples/threads/src/lib.rs`. See also
[Running tests](testing.md#running-tests).

### The `spin` example

#### What it shows

A program that hangs on purpose. It reports success, then loops for ever without ever
sleeping: the worst a stuck game can do. It proves that such a program cannot lock up
the console: the next test started after it must still work, because the runtime runs
every program at a less urgent priority than ps2link's thread, which can therefore
always interrupt and reset. It has no picture.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc spin --run` |
| In a browser | `./x web spin --run` |
| On a console | `./x ps2 spin --release --run` |
| Its checks | `./x pc spin --test`, `./x web spin --test`, `./x ps2 spin --release --test` |

The experiment is two commands, on a console:

```sh
./x ps2 spin --release --test       # reports, then hangs for ever
./x ps2 triangle --release --test   # must still start and pass
```

The second command begins by resetting the console over the network. If the reset gets
through, the proof is made.

#### Reading the output

```text
spin: reporting, then looping forever
PS2TEST status=0
```

The runner stops reading at the `PS2TEST` line and reports a pass; it does not wait
for the program to end, which on a console it never does. On a PC and the web the
program ends after the two lines.

#### Controls

None.

#### Its assets

None.

#### A tour of the source

One file, `examples/spin/src/lib.rs`, and this is all of its code:

From `examples/spin/src/lib.rs`, lines 11-18:

```rust
fn main() {
    println!("spin: reporting, then looping forever");
    println!("PS2TEST status=0");
    #[cfg(target_arch = "mips64")]
    loop {
        core::hint::spin_loop();
    }
}
```

It prints the result line itself, without `ps2_rt::test::finish`, because `finish`
ends the program and this one must go on. `core::hint::spin_loop()` tells the
processor that the loop is a wait; it does not sleep and does not let any other thread
of the same or a lower priority run. What makes the proof work is not in this file: it
is the runtime's change of priority before `main`, shown under
[`threads`](#the-threads-example).

#### What it checks

No named checks. None: it reports success, then hangs. The check is the *next*
program: that it starts.

#### Ideas to change

| Change | What happens |
|---|---|
| Delete the line `println!("PS2TEST status=0");` | On a PC the program prints its first line and ends; the runner reports `pc-test: TIMEOUT or crash before a result` and exits with 124. A program that says nothing counts as hung |
| Report a failure: `println!("PS2TEST status=3");` | `pc-test: FAIL status=3`. The runner takes the number as it is |
| Remove `#[cfg(target_arch = "mips64")]` above the loop | By reading `tools/pc-test`: the runner stops reading at the result line, so the test still passes on a PC; the program itself would loop until the runner's time limit ends it |
| Remove the loop | By reading `main` and `entry!` in `crates/ps2-rt/src/lib.rs`: an ordinary program that reports and ends, on every platform. Nothing is proved any more |

#### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2. Files: `examples/spin/src/lib.rs`. See also
[The protocol](testing.md#the-protocol) and
[Troubleshooting](troubleshooting.md), for a console that does not answer.

## Related chapters

- [Performance](performance.md): what to do with a measured number, and the costs
  measured so far.
- [Debugging](debugging.md): the frame counters that `stress` prints, on screen in your
  own game.
- [Testing](testing.md): the checks and the `PS2TEST` protocol all of these use, and
  `selftest`, the engine's own test.
- [Platforms](PLATFORMS.md): what is the same on a console, a PC and the web, and what
  cannot be promised.
- [Architecture](ARCHITECTURE.md): the vector unit and the path of a triangle.
- [Vector maths on VU0](vu0.md): the other vector unit, and why floats differ between
  a console and a PC.
- [Blend modes](effects/blend-modes.md): what `blends` is waiting to confirm.
- [The physics trial](physics-trial.md): two more programs that measure, for one
  decision.
- [The examples' gallery](gallery.md) runs each of these in a web page, with its code
  beside it.
