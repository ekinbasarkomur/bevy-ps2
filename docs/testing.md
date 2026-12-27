# Testing a game

Every example in this repository is its own test, and your game can be too. The same
checks run on a PC, in WebAssembly and on a real PlayStation 2.

## Who tests what

| Where | What runs | By whom |
|---|---|---|
| **PC** | Every example's checks, under the console's limits: the same heap, stack and video memory, drawing through the software model of the graphics chip | CI on every push and pull request; you, with `tools/matrix pc` |
| **Web** | The same checks in WebAssembly under Node | CI; you, with `tools/matrix web` |
| **PS2 build** | Every example is compiled and linked for the console, its instructions are checked against what the CPU can run, and its size against the memory budget. Nothing is *run* | CI; you, with `tools/matrix ps2` |
| **PlayStation 2** | Every example's checks on a real console, including exact comparisons of the picture | **By hand**, by someone with a console on the network: `./x ps2 <example> --release --test` |

**Tests on the PlayStation 2 itself are not automated in CI and are not run in an
emulator.** They are run by hand on a real console connected to the development
machine over the network (ps2link on the console, ps2client on the machine). A release
is only tagged after that run. Whatever has not been through it is marked as unverified
in the [changelog](../CHANGELOG.md), the [README](../README.md#examples) and these
pages.

The PC and web builds are designed so that this gap is small: they are never more
forgiving than the console ([Three platforms](PLATFORMS.md)). But speed, sound
hardware, the memory card and the console's own drivers can only be checked there.

## The protocol

A test program prints one line when it is done:

```text
PS2TEST status=N
```

N is the number of failed checks; 0 is a pass. The runners (`tools/pc-test`,
`tools/web-test.mjs`, `tools/ps2-test`) show the program's output, stop at that line,
and exit with N. Other results:

| Exit status | Meaning |
|---|---|
| 0 | Every check passed |
| 1 to 100 | That many checks failed |
| 101 | The program panicked (the message is in the output, and on the TV) |
| 102 | A CPU fault on the console: a read or write at an address that does not exist, and the like |
| 124 | No result: the program hung or crashed before the line (after 60 s on a PC, 3000 frames on the web unless the game asks for more (see [a longer self-test](#a-longer-self-test-on-the-web)), 20 s without output on a console) |
| 69 | The console did not answer (is ps2link running? is `PS2HOSTNAME` right?) |
| 75 | Another console test is running |

On a console `--test` also passes the program the word `self-play`, so a game that hands
the controller to a player it sees plugged in (`examples/gleamway`) plays its script all
the same. Running a program with `tools/ps2-test` yourself, add the word:
`tools/ps2-test target/ps2/release/gleamway.elf self-play`.

## Running tests

```sh
./x pc  bricks --test            # one example, on this machine
./x web bricks --test            # in WebAssembly, under Node
./x ps2 bricks --release --test  # on the console (needs PS2HOSTNAME)

tools/matrix pc                  # every example on this machine
tools/matrix web                 # every example under Node
tools/matrix ps2                 # build every example for the console (runs nothing)
tools/matrix pc bricks hopper    # only these

# unit tests, one at a time (the runtime's heap accounting assumes one thread)
cargo test -p ps2-softgs -p ps2-image -p ps2-audio -p ps2-rt -p bevy_ps2 -- --test-threads=1
```

### A longer self-test on the web

`tools/web-test.mjs` gives a game 3000 frames to print its result (60 s of game time at
50 Hz), then gives up with status 124. A game whose self-test plays longer asks for more
in its `Cargo.toml`:

```toml
[package.metadata.ps2]
test_frames = 6000
```

`./x web <game> --test` passes that on. For one run, `PS2_TEST_FRAMES=6000` in the
environment wins over it, and `node tools/web-test.mjs <game.wasm> --frames 6000` runs
the test by hand. Give the length of the game's recorded run (its `Recording`) and a
little more: the runner cannot read it from the program. The PC runner's limit is time
(60 s), not frames, and a PC runs a test far faster than real time.

`tools/matrix` prints a table at the end and fails if any example failed. A few
examples are left out of a column for a stated reason (a program that fails on purpose,
one that needs a console); the list is at the top of the script.

On a console, test release builds as well as debug ones: debug builds keep overflow
checks and assertions but are slower and larger. To run every example on the console:

```sh
for e in $(tools/matrix ps2 --list); do ./x ps2 "$e" --release --test || echo "FAILED: $e"; done
```

The log of each console run is kept next to the program, `target/ps2/release/<name>.elf.log`.

A game built for the console in another [build setting](build-settings.md) (optimised
for size rather than speed) is another program, and worth testing as one:
`./x ps2 <game> --release --opt=all --test` builds it in every setting and runs each on
the console in turn, with a table of sizes and verdicts at the end.

What CI does in which setting: every example is built for the console, and run on PC
and web, in the default setting. Three games are also built in every setting: `hello`
(no Bevy), `quads` (the smallest game with the plugin) and `rally` (the 3D game the
settings were timed with); a setting that does not build, link, pass the instruction
check or fit the 4 MiB budget fails the run. Not every example in every setting: each
setting is a whole build with link-time optimisation, and five of them for every
example would take hours. CI has no console, so no setting is run there; that is
`--opt=all --test` on a console.

## Writing checks

`ps2_rt::test::Checks` counts checks and prints the verdict:

```rust
use bevy_ps2::FrameStats;
use ps2_rt::test::Checks;

const CHECK_FRAME: u32 = 60;

fn checks(stats: Res<FrameStats>, players: Query<&Transform, With<Player>>) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    t.check("there is one player", players.iter().count() == 1);
    t.check("it stands on the ground", players.iter().all(|at| at.translation.y.abs() < 0.01));
    t.report();     // prints "PS2TEST status=N" and lets the game carry on
}

// in main:  .add_systems(First, checks)
```

- Put the system in `First`: it then sees the frame that was just shown, complete.
- `t.report()` keeps the program running, so the test build *is* the game;
  `t.finish()` ends the program (use it in programs that are only tests).
- Check at a fixed frame, and make everything before it the same in every run.

### Checking the picture

A program can read its own framebuffer back from video memory, on every platform, and
look at pixels or at a checksum of the whole picture:

```rust
use ps2_gs::readback::Snapshot;

let snap = Snapshot::take(&display.screen);
t.check("the sky is at the top", snap.pixel(6, 6) == SKY.pixel());
println!("framebuffer crc32 = {:#010x}", snap.crc32());
```

Add `ps2-gs.workspace = true` to the game's dependencies for this. `Color::pixel()`
gives a colour as it is stored. Mind the two screen sizes: a PAL picture is 640x512 and
an NTSC one 640x448, so measure from the middle (`display.screen.height / 2`) rather
than from the bottom.

What can be compared exactly between a console and the software model: rectangles,
sprites (textured, enlarged, tinted, half-transparent) and colour-shaded triangles are
bit for bit the same, so `quads`, `sprites`, `pictures`, `cubes` and `triangle` carry a
reference checksum from a console. Textured meshes are not exact in every pixel yet, so examples
with textured meshes check a few pixels with a tolerance instead
([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).

### A clock that is the same in every run

A check at a fixed frame only sees the same thing every time if everything before it
is the same every time. With the default clock that is not quite so: `Time::delta()`
comes from the machine's clock, and its last digits differ from run to run, on a PC as
on a console. Things that move by `delta_secs()` then end up a hair apart, which is
enough to change a pixel and with it a checksum (`examples/scene` prints a different
`framebuffer crc32` on every run for this reason).

Ask for the frame clock and time moves by exactly one TV frame per update:

```rust
App::new()
    .insert_resource(DisplaySettings { clock: Clock::Frame, ..Default::default() })
    .add_plugins(Ps2Plugin)
```

Positions can then be compared exactly (`examples/display` checks a position to the
bit) and a picture's checksum is the same on every run, in debug and release, on a PC
and on the web. Between 50 and 60 Hz the numbers differ, as the step does: keep a
checksum per region, as the examples do (`if display.screen.region == Region::Pal`).
To try a game without changing it: `PS2_CLOCK=frame ./x pc <game> --test`.
[Display options](display.md#3-the-clock) says what else the frame clock means.

A game that keeps the real clock for playing can still use Bevy's
`TimeUpdateStrategy::ManualDuration` for its scripted part and hand time back
afterwards, as `examples/tiles` and `examples/screens` do.

The sound that `jukebox` and `rally` write with `PS2_AUDIO_DUMP` differs from run to run
for the same reason, and is the same with the frame clock. A sound dump also has no fixed
length: a game that goes on after its checks writes sound until it is stopped. Compare
the samples up to the shorter file's end.

### Checks that should only run on a console

Time is only meaningful on the PS2:

```rust
if cfg!(target_arch = "mips64") {
    t.check("a frame's work fits the frame", stats.work_micros < 20_000);
}
```

That is the one place where platform-specific code is normal in a game.

### Checks for games that need a player

The PC build and the test runners have no controller. A game whose interesting state
only comes about by playing can script the player for its first seconds: separate *what
is asked for* from *who asks*, and let a script ask until the checks have run.

```rust
/// What the player (or the script) asks for this frame.
#[derive(Resource, Default)]
struct Intent { steer: f32, jump: bool }

fn control(stats: Res<FrameStats>, gamepads: Query<&Gamepad>, mut intent: ResMut<Intent>) {
    *intent = Intent::default();
    if bevy_ps2::self_play() && stats.frame <= CHECK_FRAME {
        intent.steer = 1.0;                       // the script
        intent.jump = stats.frame == 40;
        return;
    }
    let Some(gamepad) = gamepads.iter().next() else { return };
    intent.steer = gamepad.left_stick().x;        // the player
    intent.jump = gamepad.just_pressed(GamepadButton::South);
}
```

The rest of the game reads `Intent` and never knows the difference. The script runs
only while `bevy_ps2::self_play()` is true: always under test and on the console, but
not in the PC's window or on the web page, where a person plays from the first frame
(until F1 asks the game to play by itself; see
[Input](input.md#games-that-play-by-themselves)). `examples/bricks`,
`forage`, `hopper`, `menu` and `jukebox` are written this way. Make such checks
tolerant ("at least two gems"), not exact: float results can differ in the last bit
between a console and a PC, and a bouncing ball turns a last bit into a different game
within seconds.

### Scripted and recorded input

The other way leaves the game alone and scripts the *controller*: a `Recording` played
in place of the controller in a port. The game reads its `Gamepad` or its actions as
always, so the checks also cover the code that reads input.

```rust
fn setup(mut controllers: ResMut<Controllers>) {
    controllers.play(Port::ONE, Recording::new()
        .stick(1.0, 0.0, 40)                   // frames 1-40: steer right
        .hold(GamepadButton::South, 1)         // frame 41: jump
        .wait(60));
}
```

Start the recording only when `bevy_ps2::self_play()` is true
(`setup.run_if(bevy_ps2::self_play)`), so that a person who opens the game in the
window or on the page gets the controller. Run the checks in the recording's last frame
or before; after it the real controller
is back, and a test runner has none. A second port takes a second recording, an
`unplugged(frames)` step pulls the controller out, and a recording taken from a real
player (`Controllers::record`, then `Recording::save`) can be loaded from the game's
assets and played the same way. All of it is in
[Input](input.md#recorded-input-for-tests); `examples/players` is checked this way.

`bevy_ps2::self_play()` is not a way to ask whether the game runs under `--test`: it is
true on a console too, where a person may well be playing. A game that is meant to be
played there, and to play itself as its test, can also decide by the controller: the
runners on a PC and on the web never have one, so `examples/gleamway` waits a second on
its title screen and starts its recording only if no `Gamepad` has appeared, or if
`bevy_ps2::self_play_asked()` says the player pressed F1. On a console that means
running the test with nothing in port 1.

What is replayed is the controller, not the game. On a PC and on the web the clock
moves exactly one frame per frame, so a recording gives the same game every time. A
console's clock is real, so a game that moves by `Time::delta` can end up a little
elsewhere there: keep such checks tolerant, or move per frame as `examples/players`
does.

## The rule about failing tests

Never change a test to make it pass, and never delete one because it fails. A failing
check on the console means the engine or the software model is wrong, and the console
is right. If a check itself is mistaken, say why in the commit that changes it.
See [CONTRIBUTING.md](../CONTRIBUTING.md).

## What CI runs

`.github/workflows/ci.yml`, on every push to `develop` or `main` (a merge is one) and on
every pull request into either; a feature branch on its own runs nothing:

| Job | Commands |
|---|---|
| Format and clippy | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, syntax checks of the scripts, `tools/check-docs.py` |
| Unit tests | `cargo test -p ps2-softgs -p ps2-image -p ps2-audio -p ps2-rt -p bevy_ps2 -- --test-threads=1` |
| Examples on PC | `tools/matrix pc`; the starter from `./x new` builds; the [tutorial](first-game.md)'s finished game passes its checks; the same game created [outside the repository](own-repository.md) passes them through its own `./x`, and the checkout is unchanged afterwards |
| Examples on the web | `tools/matrix web`; the [gallery](gallery.md)'s self-test, `python3 tools/gallery.py --self-test`; the size guard, `python3 tools/size-guard.py web --build` |
| PS2 programs | builds the toolchain image from `docker/Dockerfile`, then `tools/matrix ps2`, and a game outside the repository built to a disc image; the size guard, `python3 tools/size-guard.py ps2`; the programs and disc images are kept as an artifact; then `hello`, `quads` and `rally` in every [build setting](build-settings.md) (`./x ps2 <game> --release --opt=all`) |

`docs.yml` builds the API documentation with warnings as errors. `release.yml` builds
the same things when a version tag is pushed.

### The size guard

A game must not grow because the engine learnt something the game does not use
([Performance](performance.md#what-a-game-pays-for-what-it-does-not-use)). The 4 MiB
budget does not catch that: it fails only when a program is finally over it.
`tools/size-guard.py` compares three release programs with the sizes written down in
`tools/size-guard.txt`, each with a margin, and fails when one is over:

| Program | What its growth means |
|---|---|
| `hello` | No Bevy and no plugin, the runtime alone: look in `ps2-rt` |
| `quads` | The smallest game with the plugin. If it grew and `hello` did not, the plugin or Bevy has put something into every game |
| `rally` | A 3D game with a level from Blender. If only it grew: the scene loader or the 3D renderer |

```sh
python3 tools/size-guard.py web --build    # builds the three for the web, then compares
python3 tools/size-guard.py ps2            # compares the .elf files of ./x ps2 <name> --release
python3 tools/size-guard.py web --record   # writes down the sizes as they are now
```

The web's figures are the size of the `.wasm` file, which any machine can build; the
console's are the RAM the program takes, as `elf-size` counts it. Both sets were
recorded on a Mac; a figure that is missing from the file is reported and passes. If a
program grew on purpose, say why in the commit and
record the new figure; if it shrank, record it too, so the guard stays tight. It is a
check of its own beside the budget, which is unchanged.

### Why there is no emulator job

An emulator needs the console's BIOS, which is Sony's and cannot be put in a public
repository or downloaded by CI, and no emulator is the reference for this project: the
console is. So CI stops at "it builds for the console and passes under the console's
limits off it", and the last step is a person with a PlayStation 2.
