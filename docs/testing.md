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
[Input](input/more.md#games-that-play-by-themselves)). `examples/bricks`,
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
[Input](input/more.md#recorded-input-for-tests); `examples/players` is checked this way.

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

## The features of this chapter, one by one

### Checks that run the same everywhere

#### What it is

A game can be its own test. It counts checks at a fixed frame and prints one line,
`PS2TEST status=N`, where N is the number of failed checks. The same checks run on a PC,
in WebAssembly and on a real PlayStation 2, and a program can read its own picture back
from video memory to compare pixels or a checksum of the whole frame.

#### Turn it on

Add a system that uses `ps2_rt::test::Checks`, and run the game with `--test`. The
runners show the program's output, stop at that line and exit with N.

```sh
./x pc  bricks --test            # on this machine
./x web bricks --test            # in WebAssembly, under Node
./x ps2 bricks --release --test  # on the console (needs PS2HOSTNAME)
```

#### Smallest example

```rust
use ps2_rt::test::Checks;

fn checks(stats: Res<FrameStats>, players: Query<&Transform, With<Player>>) {
    if stats.frame != 60 {
        return;
    }
    let mut t = Checks::new();
    t.check("there is one player", players.iter().count() == 1);
    t.report();     // prints "PS2TEST status=N" and lets the game carry on
}
// in main:  .add_systems(First, checks)
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `t.report()` / `t.finish()` | | Print the verdict and carry on, or end the program |
| `Snapshot::take(&display.screen)` | | The picture read back (`ps2_gs::readback`): `pixel(x, y)`, `crc32()` |
| `test_frames` in the game's `Cargo.toml` | 3000 | Frames the web test waits for a result; `PS2_TEST_FRAMES` for one run |
| `tools/pc-test -t`, `tools/ps2-test -t <seconds>` | 60, 20 | How long the PC runner waits; how long the console may stay silent |
| `tools/matrix <pc or web or ps2>` | every example | Every example in turn with a table; what CI runs |

Exit status: 0 is a pass, 1 to 100 that many failed checks, 101 a panic, 102 a CPU fault
on the console, 124 no result.

#### Blender properties

None: this is set in code.

#### Example program

- [`selftest`](#the-selftest-example): checks of the basics, with no picture.
- [`triangle`](measuring.md#the-triangle-example): reads the framebuffer back.
- [`quads`](first-programs.md#the-quads-example): a picture compared with a console's checksum.
- [`players`](input/more.md#the-players-example): checked through recorded input.

#### Used in

Every example in which `Checks` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](aim.md#the-aim-example) | `Checks` at `examples/aim/src/lib.rs` line 438 |  |
| [`aim-targets`](aim.md#the-aim-targets-example) | `Checks` at `examples/aim-targets/src/lib.rs` line 427 |  |
| [`assets`](assets.md#the-assets-example) | `Checks` at `examples/assets/src/lib.rs` line 108 |  |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Checks` at `examples/auto-lod/src/lib.rs` line 241 |  |
| [`beep`](audio.md#the-beep-example) | `Checks` at `examples/beep/src/lib.rs` line 76 |  |
| [`bigvram`](measuring.md#the-bigvram-example) | `Checks` at `examples/bigvram/src/lib.rs` line 172 |  |
| [`bilin`](measuring.md#the-bilin-example) | `Checks` at `examples/bilin/src/lib.rs` line 854 |  |
| [`blends`](measuring.md#the-blends-example) | `Checks` at `examples/blends/src/lib.rs` line 328 |  |
| [`bricks`](examples/bricks.md) | `Checks` at `examples/bricks/src/lib.rs` line 413 |  |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Checks` at `examples/bumps/src/lib.rs` line 646 |  |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Checks` at `examples/cameras/src/lib.rs` line 659 |  |
| [`climb`](climbing/climb.md#the-climb-example) | `Checks` at `examples/climb/src/lib.rs` line 596 |  |
| [`cubes`](models.md#the-cubes-example) | `Checks` at `examples/cubes/src/lib.rs` line 104 |  |
| [`debugs`](debugging.md#the-debugs-example) | `Checks` at `examples/debugs/src/lib.rs` line 190 |  |
| [`display`](display.md#the-display-example) | `Checks` at `examples/display/src/lib.rs` line 74 |  |
| [`dusk`](lighting/examples.md#the-dusk-example) | `Checks` at `examples/dusk/src/lib.rs` line 80 |  |
| [`echoes`](audio.md#the-echoes-example) | `Checks` at `examples/echoes/src/lib.rs` line 483 |  |
| [`ecs-bench`](measuring.md#the-ecs-bench-example) | `Checks` at `examples/ecs-bench/src/lib.rs` line 37 |  |
| [`embers`](particles/examples.md#the-embers-example) | `Checks` at `examples/embers/src/lib.rs` line 142 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Checks` at `examples/extras/src/lib.rs` line 173 |  |
| [`feet`](ik.md#the-feet-example) | `Checks` at `examples/feet/src/lib.rs` line 385 |  |
| [`files`](assets.md#the-files-example) | `Checks` at `examples/files/src/lib.rs` line 11 |  |
| [`fog`](effects/fog.md#the-fog-example) | `Checks` at `examples/fog/src/lib.rs` line 70 |  |
| [`forage`](examples/forage.md) | `Checks` at `examples/forage/src/lib.rs` line 459 |  |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | `Checks` at `examples/fullcolour/src/lib.rs` line 174 |  |
| [`gallery`](examples/gallery.md) | `Checks` at `examples/gallery/src/lib.rs` line 278 |  |
| [`gamepad`](input.md#the-gamepad-example) | `Checks` at `examples/gamepad/src/lib.rs` line 16 |  |
| [`gleamway`](examples/gleamway.md) | `Checks` at `examples/gleamway/src/demo.rs` line 738 |  |
| [`grabs`](climbing.md#the-grabs-example) | `Checks` at `examples/grabs/src/lib.rs` line 376 |  |
| [`hopper`](examples/hopper.md) | `Checks` at `examples/hopper/src/lib.rs` line 388 |  |
| [`jukebox`](audio.md#the-jukebox-example) | `Checks` at `examples/jukebox/src/lib.rs` line 376 |  |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Checks` at `examples/lantern/src/lib.rs` line 121 |  |
| [`launches`](assets.md#the-launches-example) | `Checks` at `examples/launches/src/lib.rs` line 247 |  |
| [`layers`](animation/layers.md#the-layers-example) | `Checks` at `examples/layers/src/lib.rs` line 337 |  |
| [`ledges`](climbing.md#the-ledges-example) | `Checks` at `examples/ledges/src/lib.rs` line 542 |  |
| [`levels`](levels/example.md#the-levels-example) | `Checks` at `examples/levels/src/lib.rs` line 493 |  |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Checks` at `examples/lod-props/src/lib.rs` line 414 |  |
| [`menu`](ui.md#the-menu-example) | `Checks` at `examples/menu/src/lib.rs` line 392 |  |
| [`mist`](effects/fog.md#the-mist-example) | `Checks` at `examples/mist/src/lib.rs` line 85 |  |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | `Checks` at `examples/mixes/src/lib.rs` line 74 |  |
| [`models`](models/materials.md#the-models-example) | `Checks` at `examples/models/src/lib.rs` line 130 |  |
| [`motor`](characters/intent.md#the-motor-example) | `Checks` at `examples/motor/src/lib.rs` line 658 |  |
| [`music`](audio.md#the-music-example) | `Checks` at `examples/music/src/lib.rs` line 75 |  |
| [`pictures`](2d/pictures.md#the-pictures-example) | `Checks` at `examples/pictures/src/lib.rs` line 121 |  |
| [`players`](input/more.md#the-players-example) | `Checks` at `examples/players/src/lib.rs` line 311 |  |
| [`puppet`](animation/bones.md#the-puppet-example) | `Checks` at `examples/puppet/src/lib.rs` line 258 |  |
| [`quads`](first-programs.md#the-quads-example) | `Checks` at `examples/quads/src/lib.rs` line 168 |  |
| [`rally`](examples/rally.md) | `Checks` at `examples/rally/src/lib.rs` line 544 |  |
| [`saves`](saves.md#the-saves-example) | `Checks` at `examples/saves/src/lib.rs` line 42 |  |
| [`scene`](examples/scene.md) | `Checks` at `examples/scene/src/lib.rs` line 266 |  |
| [`screens`](ui.md#the-screens-example) | `Checks` at `examples/screens/src/lib.rs` line 907 |  |
| [`selftest`](#the-selftest-example) | `Checks` at `examples/selftest/src/lib.rs` line 28 |  |
| [`shades`](measuring.md#the-shades-example) | `Checks` at `examples/shades/src/lib.rs` line 280 |  |
| [`slots`](saves.md#the-slots-example) | `Checks` at `examples/slots/src/lib.rs` line 158 |  |
| [`sparks`](particles/examples.md#the-sparks-example) | `Checks` at `examples/sparks/src/lib.rs` line 239 |  |
| [`sprites`](2d/pictures.md#the-sprites-example) | `Checks` at `examples/sprites/src/lib.rs` line 189 |  |
| [`stress`](measuring.md#the-stress-example) | `Checks` at `examples/stress/src/lib.rs` line 324 |  |
| [`surfaces`](effects.md#the-surfaces-example) | `Checks` at `examples/surfaces/src/lib.rs` line 102 |  |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `Checks` at `examples/sweeps/src/lib.rs` line 407 |  |
| [`targets`](aim.md#the-targets-example) | `Checks` at `examples/targets/src/lib.rs` line 618 |  |
| [`texels`](measuring.md#the-texels-example) | `Checks` at `examples/texels/src/lib.rs` line 293 |  |
| [`tiles`](examples/tiles.md) | `Checks` at `examples/tiles/src/lib.rs` line 747 |  |
| [`triangle`](measuring.md#the-triangle-example) | `Checks` at `examples/triangle/src/lib.rs` line 52 |  |
| [`tweens`](time.md#the-tweens-example) | `Checks` at `examples/tweens/src/lib.rs` line 485 |  |
| [`vu1test`](measuring.md#the-vu1test-example) | `Checks` at `examples/vu1test/src/lib.rs` line 26 |  |
| [`walker`](characters.md#the-walker-example) | `Checks` at `examples/walker/src/lib.rs` line 570 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2**, by hand over the network. Tests on
  the console are not automated in CI and no emulator is used.
- Rectangles, sprites and colour-shaded triangles compare bit for bit between a console
  and the software model. Textured meshes do not yet: check a few pixels with a tolerance.
- A PAL picture is 640x512 and an NTSC one 640x448: measure from the middle.
- Times mean something only on the console: guard them with `cfg!(target_arch = "mips64")`.

#### Guide and reference

- Guide: [Testing a game](#writing-checks),
  [the protocol](#the-protocol), [checking the picture](#checking-the-picture)
- Reference: [`FrameStats`](reference.md#framestats), [`Color`](reference.md#color),
  [`Recording`](reference.md#recording)
- Related features: [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame),
  [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves),
  [Random numbers that repeat](time.md#random-numbers-that-repeat), [Crash screens](troubleshooting.md#crash-screens)

## The examples of this chapter

### The `selftest` example

#### What it shows

Checks that the basics behave on the real console: 64-bit and 128-bit integers, hardware
floats, the heap, formatting and atomics.

#### Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc selftest --run` |
| In a browser | `./x web selftest --run` |
| On a console | `./x ps2 selftest --release --run` |
| Its checks | `./x pc selftest --test`, `./x web selftest --test`, `./x ps2 selftest --release --test` |

#### Controls

None: it prints its lines and ends.

#### What it checks

28 checks in a run on a PC (`./x pc selftest --test`); the program prints each with `ok`
or `FAIL`:

- u64 add (fib 50)
- u64 mul
- u64 div/rem
- i64 negative div
- u128 mul
- u32 div by variable
- f32 add
- f32 sub
- f32 mul
- f32 div
- f32 sqrt
- f32 compare
- f32 -> i32
- i32 -> f32
- f32 min/max
- f32 loop sum
- f64 (software) mul
- Box
- Vec 1000 sum
- String
- format! int/float
- 64-byte aligned alloc
- AtomicU32
- AtomicU64
- compare_exchange
- Transform layout
- VU0 agrees with the FPU
- VU0 points into clip space

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 28 |
| [Vector maths on VU0](vu0.md#vector-maths-on-vu0-1) | `vu0` at `src/lib.rs` line 197 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `portable-atomic`, `glam`.
- **Assets:** none: everything is made in code.

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/selftest/src/lib.rs`.

#### See also

- Guide: [Writing checks](#writing-checks)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
