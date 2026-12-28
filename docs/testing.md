# Testing a game

A game changes every day while it is made, and each change can break something that
worked yesterday. A **check** is a line of code that looks at the running game and says
whether one thing is still as it should be: "there are 500 squares on screen", "the
player stands on the ground", "this pixel is sky". A game with checks in it tests
itself: start it, and it tells you what broke.

Every example in this repository is its own test, and your game can be too. The same
checks run on a PC, in WebAssembly and on a real PlayStation 2, and a run looks like
this everywhere:

```text
selftest
  ok    u64 add (fib 50)
  ok    u64 mul
  ok    u64 div/rem
  ...
  ok    VU0 agrees with the FPU
  ok    VU0 points into clip space
28 passed, 0 failed
PS2TEST status=0
pc-test: PASS selftest
```

*`./x pc selftest --test`: one line a check, the totals, the line the runner waits for,
and the runner's own verdict. (The `...` stands for 23 more checks.)*

## In this chapter

- [Checks that run the same everywhere](#checks-that-run-the-same-everywhere): writing
  checks, the line a test ends with, checking the picture, making every run the same,
  and games that need a player.
- [The `selftest` example](#the-selftest-example): 28 checks of the basics, without a
  picture and without Bevy.
- [Who tests what](#who-tests-what): the PC, the web, the console build, and the
  console itself.
- [Running tests](#running-tests): one example, all of them, and on a console.
- [The rule about failing tests](#the-rule-about-failing-tests).
- [What CI runs](#what-ci-runs), with [the size guard](#the-size-guard).
- [Related chapters](#related-chapters).

## Checks that run the same everywhere

**Why:** a console game is built on one machine and runs on another, and what works on
the PC can fail on the console. Checks that are part of the game go wherever the game
goes. They need no test framework and no second program: the test build *is* the game.

### Writing checks

`ps2_rt::test::Checks` counts checks and prints the verdict. The smallest program that
uses it has no Bevy in it at all. These lines are the beginning and the end of
`examples/selftest`:

From `examples/selftest/src/lib.rs`, lines 26-31:

```rust
fn main() {
    println!("selftest");
    let mut t = Checks::new();

    // Integers: 64-bit and 128-bit maths (the CPU has no 64-bit multiply/divide instruction).
    t.check("u64 add (fib 50)", fib(bb(50)) == 12_586_269_025);
```

From `examples/selftest/src/lib.rs`, lines 126-129:

```rust
    vu0_against_fpu(&mut t);

    t.finish();
}
```

- `Checks::new()` starts with nothing passed and nothing failed.
- `t.check(name, ok)` takes a name and a `bool`. It prints the name with `ok` or `FAIL`
  in front, and counts.
- `t.finish()` prints the totals and the line `PS2TEST status=N`, where N is the number
  of failed checks, and **ends the program**. Use it in programs that are only tests.

A game is not over when its checks are. In a Bevy game the checks are a system that
does nothing until one fixed frame, and ends with `t.report()` instead: the same two
lines, and then the game carries on. This is `examples/quads`:

From `examples/quads/src/lib.rs`, lines 44-46:

```rust
.add_systems(Startup, setup)
.add_systems(Update, (bounce, steer))
.add_systems(First, checks)
```

From `examples/quads/src/lib.rs`, lines 165-184:

```rust
if stats.frame != CHECK_FRAME {
    return;
}
let mut t = Checks::new();
// ...
t.check(
    "all quads are drawn",
    stats.quads == BOUNCERS + 2 && quads.iter().count() as u32 == stats.quads,
);
```

From `examples/quads/src/lib.rs`, lines 222-222:

```rust
t.report(); // the test runner stops here; the game keeps running
```

- `stats` is [`FrameStats`](debugging/counters-and-example.md#frame-counters); `stats.frame` counts the
  frames shown so far. `CHECK_FRAME` is 150 in `quads`: three seconds in.
- The system is in **`First`**, the first schedule of a frame. There it sees the frame
  that was just shown, complete: every system of that frame has run, its picture is on
  screen, and its counts are in `FrameStats`.
- Check at a fixed frame, and make everything before it the same in every run. The
  rest of this part is about how.

### The protocol

A test program prints one line when it is done:

```text
PS2TEST status=N
```

N is the number of failed checks; 0 is a pass. The runners (`tools/pc-test`,
`tools/web-test.mjs`, `tools/ps2-test`) show the program's output, stop at that line,
and exit with N. `./x <platform> <game> --test` builds the game and hands it to the
runner. Other results:

| Exit status | Meaning |
|---|---|
| 0 | Every check passed |
| 1 to 100 | That many checks failed |
| 101 | The program panicked, on a console or on the web: the message is in the output (and on the TV), followed by `PS2TEST status=101`. On a PC a panic ends the program without that line, and the runner reports 124 |
| 102 | A CPU fault on the console: a read or write at an address that does not exist, and the like |
| 124 | No result: the program hung or crashed before the line (after 60 s on a PC, 3000 frames on the web unless the game asks for more (see [a longer self-test](#a-longer-self-test-on-the-web)), 60 s without output on a console) |
| 69 | The console did not answer (is ps2link running? is `PS2HOSTNAME` right?) |
| 75 | Another console test is running |

On a console `--test` also passes the program the word `self-play`, so a game that hands
the controller to a player it sees plugged in (`examples/gleamway`) plays its script all
the same. Running a program with `tools/ps2-test` yourself, add the word:
`tools/ps2-test target/ps2/release/gleamway.elf self-play`.

What each failure looks like is in
[Troubleshooting: Crash screens](troubleshooting.md#crash-screens).

### Checking the picture

A program can read its own framebuffer back from video memory, on every platform, and
look at pixels or at a checksum of the whole picture. `quads` does both:

From `examples/quads/src/lib.rs`, lines 208-221:

```rust
let snap = Snapshot::take(&display.screen);
t.check(
    "marker is on top at the top-left corner",
    snap.pixel(4, 4) == MARKER.pixel() && snap.pixel(30, 14) == MARKER.pixel(),
);
t.check(
    "player square is at the centre",
    snap.pixel(320, display.screen.height / 2) == PLAYER.pixel(),
);
let crc = snap.crc32();
println!("framebuffer crc32 = {crc:#010x}");
if hz == 50 {
    t.check("picture is identical to the reference", crc == PAL_CRC32);
}
```

- `Snapshot` is `ps2_gs::readback::Snapshot`; add `ps2-gs.workspace = true` to the
  game's dependencies for it. `display` is the [`Display`](reference.md#display)
  resource.
- `snap.pixel(x, y)` is one pixel, counted from the top left. `Color::pixel()` gives a
  colour as it is stored, to compare with.
- `snap.crc32()` is one number for the whole picture: if any pixel changes, it changes.
  `PAL_CRC32` was read from a real console, so this check says "the picture is, bit for
  bit, what a PlayStation 2 draws".
- Mind the two screen sizes: a PAL picture is 640x512 and an NTSC one 640x448, so
  measure from the middle (`display.screen.height / 2`) rather than from the bottom,
  and keep a checksum per region (`if hz == 50`).

What can be compared exactly between a console and the software model: rectangles,
sprites (textured, enlarged, tinted, half-transparent) and colour-shaded triangles are
bit for bit the same, so `quads`, `sprites`, `pictures`, `cubes` and `triangle` carry a
reference checksum from a console. Textured meshes are not exact in every pixel yet, so
examples with textured meshes check a few pixels with a tolerance instead
([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).

To find where a thing of the 3D world is in the picture, ask the camera:
`examples/debugs` turns a point of the world into a pixel with `View::world_to_screen`
and reads that pixel ([its tour](debugging/counters-and-example.md#the-debugs-example)).

### A clock that is the same in every run

A check at a fixed frame only sees the same thing every time if everything before it
is the same every time. With the default clock that is not quite so: the last digits
of `Time::delta()` differ from run to run. Things that move by `delta_secs()` then end
up a hair apart, which is enough to change a pixel and with it a checksum.

Ask for the frame clock and time moves by exactly one TV frame per update:

From `examples/display/src/lib.rs`, lines 79-85:

```rust
App::new()
    // Before the plugin: it opens the screen.
    .insert_resource(DisplaySettings {
        clock: Clock::Frame,
        ..Default::default()
    })
    .add_plugins(Ps2Plugin)
```

Positions can then be compared exactly (`examples/display` checks a position to the
bit) and a picture's checksum is the same on every run, in debug and release, on a PC
and on the web. Between 50 and 60 Hz the numbers differ, as the step does: keep a
checksum per region. To try a game without changing it:
`PS2_CLOCK=frame ./x pc <game> --test`.
[A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) says what
else the frame clock means.

`examples/scene` keeps the default clock and shows the difference. Two runs of
`./x pc scene --release --test` printed `framebuffer crc32 = 0xf3e0bc81` and
`0x571711c1`; two runs with `PS2_CLOCK=frame` in front both printed `0xe44edf72`. Its
18 checks pass in all four runs, because none of them compares the checksum: it is
only printed.

A game that keeps the real clock for playing can still use Bevy's
`TimeUpdateStrategy::ManualDuration` for its scripted part and hand time back
afterwards, as `examples/tiles` and `examples/screens` do.

The sound that `jukebox` and `rally` write with `PS2_AUDIO_DUMP` differs from run to run
for the same reason, and is the same with the frame clock. A sound dump also has no fixed
length: a game that goes on after its checks writes sound until it is stopped. Compare
the samples up to the shorter file's end.

### Checks that should only run on a console

Time is only meaningful on the PS2. A check of a time is guarded with
`cfg!(target_arch = "mips64")`, the console's processor; the lines of `quads` that do
it are quoted under
[Times mean something only on a console](debugging/counters-and-example.md#times-mean-something-only-on-a-console).
That is the one place where platform-specific code is normal in a game.

### Checks for games that need a player

The PC build and the test runners have no controller. A game whose interesting state
only comes about by playing can script the player for its first seconds: separate *what
is asked for* from *who asks*, and let a script ask until the checks have run.
What is asked for is best a component on the player's character. For a character that walks
it is the engine's [`MoveIntent`](reference.md#moveintent), and in `examples/hopper` a
script writes it: it heads for the next gem and jumps where the floor changes.

From `examples/hopper/src/lib.rs`, lines 353-384:

```rust
    };
    let next_gem = gems
        .iter()
        .map(|(at, pickup)| (pickup.0, at.translation()))
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let goal = goals.iter().next().map(|goal| goal.translation);
    let Some(target) = next_gem.map(|(_, place)| place).or(goal) else {
        return;
    };
    let way = (target - at.translation).with_y(0.0).normalize_or_zero();
    // ...
    stats: Res<FrameStats>,
    mut hoppers: Query<(Entity, &mut MoveIntent), (With<Hopper>, Without<PlayerInput>)>,
) {
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        return;
    }
    for (hopper, mut intent) in &mut hoppers {
        intent.stop();
        commands.entity(hopper).insert(by_controller());
```

When the checks have run, or at once where a person plays, another system gives the hopper
the components of a player, and from then on the controller writes the same `MoveIntent`:

From `examples/hopper/src/lib.rs`, lines 264-381:

```rust
fn by_controller() -> (PlayerInput, MoveFromAction) {
    (PlayerInput(Port::ONE), MoveFromAction::new(MOVE).jump(HOP))
}
// ...
fn hand_over(
    mut commands: Commands,
    stats: Res<FrameStats>,
    mut hoppers: Query<(Entity, &mut MoveIntent), (With<Hopper>, Without<PlayerInput>)>,
) {
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        return;
    }
```

For a wish the engine has no component for, make one. `examples/bricks` moves a bat and
serves a ball, so its bat has a `Wish`:

From `examples/bricks/src/lib.rs`, lines 84-91:

```rust
/// What the player (or the script) asks of the bat this frame.
#[derive(Component, Default)]
struct Wish {
    /// −1 (left) to 1 (right).
    steer: f32,
    serve: bool,
    again: bool,
}
```

The rest of the game reads the component and never knows who wrote it. The script runs
only while `bevy_ps2::self_play()` is true: always under test and on the console, but
not in the PC's window or on the web page, where a person plays from the first frame
(until F1 asks the game to play by itself; see
[Games that play by themselves](input/more.md#games-that-play-by-themselves)).
`examples/bricks` and `hopper` are written this way; `forage` and `jukebox` too, with the
wish in a resource (`Intent`) and not on an entity. Make
such checks tolerant ("at least two gems"), not exact: float results can differ in the
last bit between a console and a PC, and a bouncing ball turns a last bit into a
different game within seconds.

### Scripted and recorded input

The other way leaves the game alone and scripts the *controller*: a
[`Recording`](reference.md#recording) played in place of the controller in a port. The
game reads its `Gamepad` or its actions as always, so the checks also cover the code
that reads input. `examples/players` writes down what player 1's controller does, frame
by frame:

From `examples/players/src/lib.rs`, lines 111-121:

```rust
let one = Recording::new()
    .wait(4) //                     1-4
    .stick(1.0, 0.0, 20) //         5-24   60 pixels to the right
    .wait(2) //                    25-26
    .hold(South, 3) //             27-29   a hop, however long ✕ is held
    .wait(1) //                    30
    .hold(South, 1) //             31      another
    .wait(2) //                    32-33
    .hold(East, 2) //              34-35   rumble
    .wait(15) //                   36-50
    .hold(DPadDown, 10); //        51-60   30 pixels down
```

and plays it, only where the game may play by itself:

From `examples/players/src/lib.rs`, lines 161-165:

```rust
if bevy_ps2::self_play() {
    controllers.record(Port::ONE, one.frames() as usize);
    controllers.play(Port::ONE, one.clone());
    controllers.play(Port::TWO, two);
}
```

Run the checks in the recording's last frame or before; after it the real controller is
back, and a test runner has none. A second port takes a second recording, an
`unplugged(frames)` step pulls the controller out, and a recording taken from a real
player (`Controllers::record`, then `Recording::save`) can be loaded from the game's
assets and played the same way. All of it is in
[Recorded input for tests](input/more.md#recorded-input-for-tests).

`bevy_ps2::self_play()` is not a way to ask whether the game runs under `--test`: it is
true on a console too, where a person may well be playing. A game that is meant to be
played there, and to play itself as its test, can also decide by the controller: the
runners on a PC and on the web never have one, so `examples/gleamway` waits a second on
its title screen and starts its recording only if no `Gamepad` has appeared, or if
`bevy_ps2::self_play_asked()` says the player pressed F1. On a console that means
running the test with nothing in port 1.

What is replayed is the controller, not the game. A game that moves by `Time::delta`
can end up a little elsewhere on a console, whose clock is real: keep such checks
tolerant, ask for the [frame clock](#a-clock-that-is-the-same-in-every-run), or move per
frame as `examples/players` does.

### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `t.check(name, ok)` | | One check: prints `ok` or `FAIL` and the name, and counts |
| `t.report()` / `t.finish()` | | Print the verdict and carry on, or end the program |
| `t.passed`, `t.failed` | 0 | The counts so far, for a program that wants them |
| `ps2_rt::test::finish(status)` | | The line alone, with a status of your own, and the end of the program |
| `Snapshot::take(&display.screen)` | | The picture read back (`ps2_gs::readback`): `pixel(x, y)`, `crc32()` |
| `test_frames` in the game's `Cargo.toml` | 3000 | Frames the web test waits for a result; `PS2_TEST_FRAMES` for one run |
| `tools/pc-test -t <seconds>`, `tools/ps2-test -t <seconds>` | 60, 20 | How long the PC runner waits; how long the console may stay silent |
| `tools/matrix <pc or web or ps2>` | every example | Every example in turn with a table; what CI runs |

There are no Blender properties: all of this is set in code.

### Try changing

The first two rows are in `examples/selftest/src/lib.rs` (run `./x pc selftest --test`),
the others in `examples/quads/src/lib.rs` (`./x pc quads --test`, 7 checks on a PC).
Put an example back with `git checkout examples/<name>`.

| Change | What you see | What the checks report |
|---|---|---|
| `selftest`: `fib(bb(50)) == 12_586_269_025` to `12_586_269_026` | The first line reads `  FAIL  u64 add (fib 50)`. Every other check still runs: a failed check does not stop the program | `27 passed, 1 failed`, then `PS2TEST status=1`, and the runner says `pc-test: FAIL status=1` |
| `selftest`: the line `t.check("Box", *boxed == 42);` to `assert!(*boxed == 43, "the box holds {}", *boxed);` | The program stops at that line with a panic. The checks after it never run and no totals are printed. On a PC: `thread 'game' … panicked at …/src/lib.rs:74:5:` and `the box holds 42`. On the web: `PANIC: panicked at …/src/lib.rs:74:5:` and the same message | On a PC no result: `pc-test: TIMEOUT or crash before a result`, status 124. On the web `PS2TEST status=101` and `web-test: FAIL status=101` |
| `quads`: `const BOUNCERS: u32 = 500;` to `250` | Half as many squares bounce | "picture is identical to the reference" fails: the program prints `framebuffer crc32 = 0x048696b9`, which is not the console's `0x3d83e41d`. The other 6 pass, also "all quads are drawn", which counts against `BOUNCERS` |
| `quads`: `const CHECK_FRAME: u32 = 150;` to `151` | Nothing different on screen; the checks run one frame later | "picture is identical to the reference" fails: one frame on, the squares have moved. The other 6 pass |
| `quads`: `.add_systems(First, checks)` to `.add_systems(Update, checks)` | Nothing different | all 7 checks still pass, with the same checksum: the picture on screen and `FrameStats` are still the last frame's while `Update` runs. `First` is the habit because there no system of the new frame has moved anything yet, so the entities still match the picture |
| `quads`: delete the line `.add_systems(First, checks)` | The game runs as ever and prints `quads`; the test waits a minute | no result: `pc-test: TIMEOUT or crash before a result`, status 124 |

### Common mistakes

- **`pc-test: TIMEOUT or crash before a result`**: the program never printed the line.
  It has no checks, the check system returns before its frame, or it stopped with a
  panic first: look at the output above.
- **The test passes but the window closes at once**: the checks end with `t.finish()`.
  A game ends them with `t.report()`.
- **A check passes on one run and fails on the next**: something before it differs
  from run to run. Ask for the [frame clock](#a-clock-that-is-the-same-in-every-run),
  and use [random numbers that repeat](time/tweens.md#random-numbers-that-repeat).
- **A check fails only in the window**: where a person plays, the script does not run.
  Guard the checks with `bevy_ps2::self_play()` as well, as `hopper` and `players` do.
- **A check of a pixel fails on an NTSC console**: the picture is 448 lines high there.
  Measure from the middle.
- **A checksum differs between a PC and a console**: the picture has textured meshes,
  which are not exact in every pixel. Check a few pixels with a tolerance.
- **A check was changed until it passed**: see
  [the rule about failing tests](#the-rule-about-failing-tests).

### Used in

Every example in which `Checks` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`actors`](characters/intent.md#the-actors-example) | `Checks` at `examples/actors/src/lib.rs` line 527 | 7 `.check(` calls, one of them in a loop over what the script's parts noted on the way; ends with `report()`. It looks at what three characters did with their actions |
| [`aim`](aim/assist.md#the-aim-example) | `Checks` at `examples/aim/src/lib.rs` line 438 | 10 `.check(` calls; ends with `report()`, and the game plays on |
| [`aim-targets`](aim/targets-by-property.md#the-aim-targets-example) | `Checks` at `examples/aim-targets/src/lib.rs` line 427 | 11 `.check(` calls; ends with `report()`, and the game plays on |
| [`assets`](assets.md#the-assets-example) | `Checks` at `examples/assets/src/lib.rs` line 108 | 8 `.check(` calls; ends with `report()`, and the game plays on |
| [`auto-lod`](lod/examples.md#the-auto-lod-example) | `Checks` at `examples/auto-lod/src/lib.rs` line 250 | 8 `.check(` calls; ends with `report()`, and the game plays on |
| [`beep`](audio.md#the-beep-example) | `Checks` at `examples/beep/src/lib.rs` line 76 | 2 `.check(` calls; ends with `report()`, and the game plays on |
| [`bigvram`](measuring/time-and-memory.md#the-bigvram-example) | `Checks` at `examples/bigvram/src/lib.rs` line 172 | 10 `.check(` calls; ends with `report()`, and the game plays on |
| [`bilin`](measuring/pictures.md#the-bilin-example) | `Checks` at `examples/bilin/src/lib.rs` line 854 | 3 `.check(` calls; ends with `finish()`, which ends the program |
| [`blast`](blast/example.md#the-blast-example) | `Checks` at `examples/blast/src/lib.rs` line 620 | 26 `.check(` calls; ends with `report()`. It looks at who was hurt, by how much, and where each blast was |
| [`blends`](measuring/pictures.md#the-blends-example) | `Checks` at `examples/blends/src/lib.rs` line 328 | 3 `.check(` calls; ends with `finish()`, which ends the program |
| [`bot`](ecs/the-bot.md#the-bot-example) | `Checks` at `examples/bot/src/lib.rs` line 569 | 14 `.check(` calls; ends with `report()`. It looks at the states the bots went through |
| [`bricks`](examples/bricks.md) | `Checks` at `examples/bricks/src/lib.rs` line 468 | 8 `.check(` calls; ends with `report()`, and the game plays on |
| [`bumps`](collision/colliders-and-triggers.md#the-bumps-example) | `Checks` at `examples/bumps/src/lib.rs` line 679 | 19 `.check(` calls; ends with `report()`, and the game plays on |
| [`cameras`](camera/more-cameras.md#the-cameras-example) | `Checks` at `examples/cameras/src/lib.rs` line 687 | 5 `.check(` calls; ends with `report()`, and the game plays on |
| [`city`](city.md#the-city-example) | `Checks` at `examples/city/src/measure.rs` line 255 | 25 `.check(` calls; ends with `report()`. It looks at what was loaded, spawned and drawn on a tour of the city |
| [`climb`](climbing/climb.md#the-climb-example) | `Checks` at `examples/climb/src/lib.rs` line 596 | 9 `.check(` calls; ends with `report()`, and the game plays on |
| [`cubes`](models.md#the-cubes-example) | `Checks` at `examples/cubes/src/lib.rs` line 104 | 10 `.check(` calls; ends with `report()`, and the game plays on |
| [`debugs`](debugging/counters-and-example.md#the-debugs-example) | `Checks` at `examples/debugs/src/lib.rs` line 190 | 4 `.check(` calls; ends with `report()` and plays on; one path ends the program with `finish()` |
| [`display`](display.md#the-display-example) | `Checks` at `examples/display/src/lib.rs` line 74 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`doors`](levels/flow.md#the-doors-example) | `Checks` at `examples/doors/src/lib.rs` line 465 | 16 `.check(` calls; ends with `report()`. It looks at three doors taken, the phases, the states and where the player arrived |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `Checks` at `examples/draw-distance/src/lib.rs` line 780 | 23 `.check(` calls; ends with `report()`. It looks at what was drawn with a draw distance and without one |
| [`dusk`](lighting/examples.md#the-dusk-example) | `Checks` at `examples/dusk/src/lib.rs` line 80 | 24 `.check(` calls; ends with `report()` and plays on; one path ends the program with `finish()` |
| [`echoes`](audio/volumes-and-places.md#the-echoes-example) | `Checks` at `examples/echoes/src/lib.rs` line 483 | 18 `.check(` calls; ends with `report()`, and the game plays on |
| [`ecs-bench`](measuring/time-and-memory.md#the-ecs-bench-example) | `Checks` at `examples/ecs-bench/src/lib.rs` line 37 | 3 `.check(` calls; ends with `finish()`, which ends the program |
| [`embers`](particles/examples.md#the-embers-example) | `Checks` at `examples/embers/src/lib.rs` line 142 | 11 `.check(` calls; ends with `report()`, and the game plays on |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Checks` at `examples/extras/src/lib.rs` line 173 | 19 `.check(` calls; ends with `report()`, and the game plays on |
| [`feet`](ik.md#the-feet-example) | `Checks` at `examples/feet/src/lib.rs` line 385 | 11 `.check(` calls; ends with `report()`, and the game plays on |
| [`fields`](tiles/examples.md#the-fields-example) | `Checks` at `examples/fields/src/lib.rs` line 368 | 15 `.check(` calls; ends with `report()`. It looks at which tiles came and went |
| [`files`](assets/files.md#the-files-example) | `Checks` at `examples/files/src/lib.rs` line 11 | 7 `.check(` calls; ends with `finish()`, which ends the program |
| [`fog`](effects/fog.md#the-fog-example) | `Checks` at `examples/fog/src/lib.rs` line 70 | 7 `.check(` calls; ends with `report()`, and the game plays on |
| [`forage`](examples/forage.md) | `Checks` at `examples/forage/src/lib.rs` line 459 | 10 `.check(` calls; ends with `report()`, and the game plays on |
| [`fullcolour`](2d/pictures.md#the-fullcolour-example) | `Checks` at `examples/fullcolour/src/lib.rs` line 174 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`gallery`](examples/gallery.md) | `Checks` at `examples/gallery/src/lib.rs` line 278 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`gamepad`](input.md#the-gamepad-example) | `Checks` at `examples/gamepad/src/lib.rs` line 16 | 4 `.check(` calls; ends with `report()` and plays on; one path ends the program with `finish()` |
| [`gleamway`](examples/gleamway.md) | `Checks` at `examples/gleamway/src/demo.rs` line 742 | 33 `.check(` calls; ends with `report()`, and the game plays on |
| [`grabs`](climbing.md#the-grabs-example) | `Checks` at `examples/grabs/src/lib.rs` line 376 | 15 `.check(` calls; ends with `report()`, and the game plays on |
| [`guards`](sight/guards.md#the-guards-example) | `Checks` at `examples/guards/src/lib.rs` line 1007 | 18 `.check(` calls, one of them in a loop over what the script's parts noted on the way; ends with `report()`. It looks at what the guards saw and did |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `Checks` at `examples/hitboxes/src/lib.rs` line 402 | 12 `.check(` calls; ends with `report()`. It looks at whom each swing hurt, and how often |
| [`hopper`](examples/hopper.md) | `Checks` at `examples/hopper/src/lib.rs` line 474 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`jukebox`](audio/music.md#the-jukebox-example) | `Checks` at `examples/jukebox/src/lib.rs` line 376 | 11 `.check(` calls; ends with `report()`, and the game plays on |
| [`lantern`](lighting/examples.md#the-lantern-example) | `Checks` at `examples/lantern/src/lib.rs` line 121 | 24 `.check(` calls; ends with `report()` and plays on; one path ends the program with `finish()` |
| [`launches`](assets/files.md#the-launches-example) | `Checks` at `examples/launches/src/lib.rs` line 247 | 6 `.check(` calls; ends with `report()`, and the game plays on |
| [`layers`](animation/layers.md#the-layers-example) | `Checks` at `examples/layers/src/lib.rs` line 411 | 8 `.check(` calls; ends with `report()`, and the game plays on |
| [`ledges`](climbing.md#the-ledges-example) | `Checks` at `examples/ledges/src/lib.rs` line 542 | 11 `.check(` calls; ends with `report()`, and the game plays on |
| [`levels`](levels/example.md#the-levels-example) | `Checks` at `examples/levels/src/lib.rs` line 502 | 20 `.check(` calls; ends with `report()`, and the game plays on |
| [`lifecycle`](lifecycle/example.md#the-lifecycle-example) | `Checks` at `examples/lifecycle/src/lib.rs` line 1113 | 35 `.check(` calls; ends with `report()`. It looks at the order of the lines in the game's own log |
| [`lod`](lod/examples.md#the-lod-example) | `Checks` at `examples/lod/src/lib.rs` line 269 | 8 `.check(` calls; ends with `report()`. It looks at the versions of a tower and a pillar, there and back |
| [`lod-props`](lod/examples.md#the-lod-props-example) | `Checks` at `examples/lod-props/src/lib.rs` line 414 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`menu`](ui.md#the-menu-example) | `Checks` at `examples/menu/src/lib.rs` line 392 | 6 `.check(` calls; ends with `report()`, and the game plays on |
| [`mist`](effects/fog.md#the-mist-example) | `Checks` at `examples/mist/src/lib.rs` line 85 | 17 `.check(` calls; ends with `report()`, and the game plays on |
| [`mixes`](effects/blend-modes.md#the-mixes-example) | `Checks` at `examples/mixes/src/lib.rs` line 74 | 10 `.check(` calls; ends with `report()`, and the game plays on |
| [`models`](models/materials.md#the-models-example) | `Checks` at `examples/models/src/lib.rs` line 130 | 7 `.check(` calls; ends with `report()`, and the game plays on |
| [`motor`](characters/intent.md#the-motor-example) | `Checks` at `examples/motor/src/lib.rs` line 658 | 9 `.check(` calls; ends with `report()`, and the game plays on |
| [`moves`](characters/moves.md#the-moves-example) | `Checks` at `examples/moves/src/lib.rs` line 1005 | 9 `.check(` calls, one of them in a loop over what the script's parts noted on the way; ends with `report()`. It looks at how far each move went and what stopped it |
| [`music`](audio/music.md#the-music-example) | `Checks` at `examples/music/src/lib.rs` line 75 | 6 `.check(` calls; ends with `finish()`, which ends the program |
| [`occluders`](occluders.md#the-occluders-example) | `Checks` at `examples/occluders/src/lib.rs` line 912 | 22 `.check(` calls; ends with `report()`. It looks at what was hidden behind the boxes and what was not |
| [`pictures`](2d/pictures.md#the-pictures-example) | `Checks` at `examples/pictures/src/lib.rs` line 121 | 11 `.check(` calls; ends with `report()`, and the game plays on |
| [`platformer`](2d/bodies.md#the-platformer-example) | `Checks` at `examples/platformer/src/lib.rs` line 786 | 10 `.check(` calls, one of them in a loop over what the script's parts noted on the way; ends with `report()`. It looks at jumps, landings and falls on tiles |
| [`players`](input/more.md#the-players-example) | `Checks` at `examples/players/src/lib.rs` line 311 | 15 `.check(` calls; ends with `report()`, and the game plays on |
| [`playground`](blender/playground.md#the-playground-example) | `Checks` at `examples/playground/src/lib.rs` line 662 | 23 checks of what the properties made happen, not of what was read |
| [`projectiles`](hits/projectiles.md#the-projectiles-example) | `Checks` at `examples/projectiles/src/lib.rs` line 421 | 17 `.check(` calls; ends with `report()`. It looks at what each shot hit |
| [`puppet`](animation/bones.md#the-puppet-example) | `Checks` at `examples/puppet/src/lib.rs` line 258 | 10 `.check(` calls; ends with `report()`, and the game plays on |
| [`quads`](first-programs.md#the-quads-example) | `Checks` at `examples/quads/src/lib.rs` line 168 | 8 `.check(` calls; ends with `report()`, and the game plays on |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `Checks` at `examples/ragdoll/src/lib.rs` line 763 | 10 `.check(` calls; ends with `report()`. It looks at how the figure fell, settled and got up |
| [`rally`](examples/rally.md) | `Checks` at `examples/rally/src/lib.rs` line 544 | 8 `.check(` calls; ends with `report()`, and the game plays on |
| [`reactions`](hits/reactions.md#the-reactions-example) | `Checks` at `examples/reactions/src/lib.rs` line 746 | 19 `.check(` calls; ends with `report()`. It looks at the sounds, bursts and flashes that were made |
| [`rope`](rope.md#the-rope-example) | `Checks` at `examples/rope/src/lib.rs` line 602 | 18 `.check(` calls; ends with `report()`. It looks at how the ropes hang, swing and settle |
| [`saves`](saves.md#the-saves-example) | `Checks` at `examples/saves/src/lib.rs` line 39 | 7 `.check(` calls; ends with `finish()`, which ends the program |
| [`scene`](examples/scene.md) | `Checks` at `examples/scene/src/lib.rs` line 266 | 18 `.check(` calls; ends with `finish()`, which ends the program |
| [`screens`](ui/screens.md#the-screens-example) | `Checks` at `examples/screens/src/lib.rs` line 907 | 20 `.check(` calls; ends with `report()`, and the game plays on |
| [`selftest`](#the-selftest-example) | `Checks` at `examples/selftest/src/lib.rs` line 28 | 28 `.check(` calls; ends with `finish()`, which ends the program |
| [`shades`](measuring/pictures.md#the-shades-example) | `Checks` at `examples/shades/src/lib.rs` line 280 | 1 `.check(` call; ends with `finish()`, which ends the program |
| [`slots`](saves/slots-settings-autosave.md#the-slots-example) | `Checks` at `examples/slots/src/lib.rs` line 159 | 21 `.check(` calls; ends with `report()`, and the game plays on |
| [`sparks`](particles/examples.md#the-sparks-example) | `Checks` at `examples/sparks/src/lib.rs` line 239 | 7 `.check(` calls; ends with `report()`, and the game plays on |
| [`sprites`](2d/pictures.md#the-sprites-example) | `Checks` at `examples/sprites/src/lib.rs` line 189 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`states`](animation/states.md#the-states-example) | `Checks` at `examples/states/src/lib.rs` line 851 | 20 `.check(` calls; ends with `report()`. It looks at the animation picked for each state, and the cross-fades |
| [`streaming`](tiles/examples.md#the-streaming-example) | `Checks` at `examples/streaming/src/lib.rs` line 279 | 10 `.check(` calls; ends with `report()`. It looks at what was spawned round the runner |
| [`stress`](measuring/time-and-memory.md#the-stress-example) | `Checks` at `examples/stress/src/lib.rs` line 324 | 5 `.check(` calls; ends with `report()`, and the game plays on |
| [`surfaces`](effects.md#the-surfaces-example) | `Checks` at `examples/surfaces/src/lib.rs` line 102 | 17 `.check(` calls; ends with `report()`, and the game plays on |
| [`sweeps`](collision/sweeps.md#the-sweeps-example) | `Checks` at `examples/sweeps/src/lib.rs` line 407 | 12 `.check(` calls; ends with `report()`, and the game plays on |
| [`targets`](aim.md#the-targets-example) | `Checks` at `examples/targets/src/lib.rs` line 618 | 15 `.check(` calls; ends with `report()`, and the game plays on |
| [`texels`](measuring/pictures.md#the-texels-example) | `Checks` at `examples/texels/src/lib.rs` line 293 | 2 `.check(` calls; ends with `finish()`, which ends the program |
| [`thicket`](rules/thicket.md#the-thicket-example) | `Checks` at `examples/thicket/src/lib.rs` line 555 | 29 checks of what `record` wrote down while the script played |
| [`tiles`](examples/tiles.md) | `Checks` at `examples/tiles/src/lib.rs` line 749 | 29 `.check(` calls; ends with `report()`, and the game plays on |
| [`triangle`](measuring/pictures.md#the-triangle-example) | `Checks` at `examples/triangle/src/lib.rs` line 52 | 5 `.check(` calls; ends with `finish()`, which ends the program |
| [`tweens`](time/tweens.md#the-tweens-example) | `Checks` at `examples/tweens/src/lib.rs` line 485 | 22 `.check(` calls; ends with `report()`, and the game plays on |
| [`vu1test`](measuring/pictures.md#the-vu1test-example) | `Checks` at `examples/vu1test/src/lib.rs` line 26 | 25 `.check(` calls; ends with `finish()`, which ends the program |
| [`walker`](characters.md#the-walker-example) | `Checks` at `examples/walker/src/lib.rs` line 576 | 4 `.check(` calls; ends with `report()`, and the game plays on |
| [`workflow`](workflow/example.md#the-workflow-example) | `Checks` at `examples/workflow/src/lib.rs` line 381 | 38 `.check(` calls; ends with `report()`. It looks at the objects the kinds made, and the lines the game was told |

### What it costs

- Console status: **run on a real PlayStation 2**, by hand over the network. Tests on
  the console are not automated in CI and no emulator is used.
- A check system that waits for its frame costs one comparison a frame. Reading the
  picture back copies the whole framebuffer into memory (over a megabyte for a PAL
  picture): do it in the frame of the checks, not in every frame.
- Rectangles, sprites and colour-shaded triangles compare bit for bit between a console
  and the software model. Textured meshes do not yet: check a few pixels with a tolerance.
- A PAL picture is 640x512 and an NTSC one 640x448: measure from the middle.
- Times mean something only on the console: guard them with `cfg!(target_arch = "mips64")`.

## The `selftest` example

### What it shows

Checks that the basics behave on the real console: 64-bit and 128-bit integers,
hardware floats, the heap, formatting and atomics, the layout of Bevy's `Transform`,
and the vector maths of the second processor (VU0) against the ordinary one. It is the
first program to run on a new console, a new toolchain or a new platform: if it fails,
nothing built on top can be trusted.

There is no picture: it draws nothing. It prints its lines and ends; the beginning of
this chapter shows them.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc selftest --run` |
| In a browser | `./x web selftest --run` |
| On a console | `./x ps2 selftest --release --run` |
| Its checks | `./x pc selftest --test`, `./x web selftest --test`, `./x ps2 selftest --release --test` |

### Controls

None: it prints its lines and ends. It never reads a controller and never asks
`self_play`, so it does the same everywhere. With `--run` on a PC no window opens
(only games built on `bevy_ps2` get one), and the lines are in the terminal.

### Its assets

None. There is no `assets/` folder: every number it checks is made in code.

### A tour of the source

One file, `examples/selftest/src/lib.rs`, and no `App`: `main` is a plain function that
runs from top to bottom. `ps2_rt::entry!(main)` makes it the program's start on all
three platforms. Its first and last lines are quoted under
[Writing checks](#writing-checks).

**`black_box`.** Every input goes through `bb`, which is `core::hint::black_box`. A
compiler works out `1.5 + 2.25` while it builds the program, and the check would then
test the compiler on the PC, not the console's processor. `black_box` hides the value
from the compiler, so the sum is done when the program runs:

From `examples/selftest/src/lib.rs`, lines 51-57:

```rust
// Floats: these go through ps2_rt::float, i.e. the hardware FPU.
let (a, b) = (bb(1.5f32), bb(2.25f32));
t.check("f32 add", a + b == 3.75);
t.check("f32 sub", a - b == -0.75);
t.check("f32 mul", a * b == 3.375);
t.check("f32 div", bb(9.0f32) / bb(4.0) == 2.25);
t.check("f32 sqrt", float::sqrt(bb(144.0)) == 12.0);
```

The numbers are chosen so that the right answer is exact in a float, and `==` is fair.

**Integers.** The console's processor has no instruction to multiply or divide 64-bit
numbers, so the build supplies them in software. The first six checks prove that those
routines are linked and right.

**The heap and formatting.** A `Box`, a `Vec` of a thousand numbers, a `String` and
`format!` prove that the program can allocate and print; one check asks for memory on a
64-byte boundary, which the graphics code depends on:

From `examples/selftest/src/lib.rs`, lines 84-91:

```rust
#[repr(align(64))]
#[allow(dead_code)] // Only its address is looked at.
struct Aligned([u8; 64]);
let al = Box::new(Aligned([0; 64]));
t.check(
    "64-byte aligned alloc",
    (&*al as *const Aligned as usize) % 64 == 0,
);
```

**Atomics.** The console has one processor and no atomic instructions, so atomics are
done by switching interrupts off for a moment (`portable-atomic`). Three checks prove
that counting and compare-and-swap work, on 32 and on 64 bits.

**The layout of `Transform`.** The engine patches Bevy's `Transform` so that each of
its three fields starts on a 16-byte boundary, which lets vector-unit code load one
with a single instruction. The check fails if an update of Bevy or glam moves a field:

From `examples/selftest/src/lib.rs`, lines 120-123:

```rust
t.check(
    "Transform layout",
    (size, align, translation, rotation, scale) == (48, 16, 0, 16, 32),
);
```

**VU0 against the FPU.** `vu0_against_fpu` runs every function of `ps2_rt::vu0` and the
glam maths it stands for on the same 64 made-up inputs, and keeps the largest
difference in units in the last place (1 means the two floats are neighbours). On a PC
and the web both sides are glam, so the difference is 0; on a console it compares two
processors, and prints how many cycles each took. See
[Vector maths on VU0](vu0.md).

From `examples/selftest/src/lib.rs`, lines 267-269:

```rust
// Both round towards zero and in the same order: expected 0. A few units would still
// be harmless for drawing; more means an instruction or its order is wrong.
t.check("VU0 agrees with the FPU", worst.iter().all(|w| *w <= 4));
```

Nothing plays by itself, because nothing plays: `t.finish()` ends the program after the
last check.

### What it checks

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

What the groups prove:

- **The six integer checks**: the software routines for 64-bit and 128-bit multiply
  and divide are there and right, and a 32-bit divide by a number not known in advance
  uses the processor's own instruction correctly.
- **The ten `f32` checks**: the hardware floating-point unit adds, multiplies, divides,
  takes roots, compares and converts as Rust expects. **`f64 (software) mul`** proves
  that double precision, which the console's unit does not have, works in software.
- **`Box` to `64-byte aligned alloc`**: the heap hands out memory, gives it back, and
  honours an alignment; `format!` prints whole numbers and floats.
- **The three atomic checks**: code that counts with atomics (Bevy does) is safe here.
- **`Transform layout`**: the patch to Bevy is in place, on the console; on a PC and
  the web the same layout is checked.
- **The two VU0 checks**: the vector unit's maths and the ordinary maths agree to
  within 4 units in the last place for matrices, points, cross products and skinning.

### Ideas to change

Two more, a failing check and a panic, are under [Try changing](#try-changing).

| Change | What happens |
|---|---|
| Add `t.check("a check of my own", 2 + 2 == 4);` after the `Box` check | One more line, `ok    a check of my own`, and the totals read `29 passed, 0 failed` |
| `t.finish();` to `t.report();` | The same lines and the same verdict, 28 passed. The difference is after them: `report` returns, so `main` runs to its end instead of the program ending on the spot |
| `(48, 16, 0, 16, 32)` to `(40, 4, 0, 12, 28)` in the `Transform layout` check | `FAIL  Transform layout`, `27 passed, 1 failed`, status 1. The line above it says what the layout really is: `Transform: size 48 align 16, translation at 0, rotation at 16, scale at 32` |
| `let (a, b) = (bb(1.5f32), bb(2.25f32));` to `let (a, b) = (1.5f32, 2.25f32);` | All 28 checks still pass, and that is the trouble: nothing says whether the sums were done by the processor or worked out by the compiler while it built the program. `bb` is what makes the check mean something on a console |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Checks that run the same everywhere](#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 28 |
| [The functions of `ps2_rt::vu0`](vu0.md#the-functions-of-ps2_rtvu0) | `vu0` at `src/lib.rs` line 197 |
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`, `portable-atomic`, `glam`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2. Its one file is `examples/selftest/src/lib.rs`.
[The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## Who tests what

Checks are only worth something if they are run. This is where, and by whom:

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

## Running tests

One command builds a game and runs its checks; `tools/matrix` does it for every example
in turn.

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

`tools/matrix` prints a table at the end and fails if any example failed. A few
examples are left out of a column for a stated reason (a program that fails on purpose,
one that needs a console); the list is at the top of the script.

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

### On a console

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

## The rule about failing tests

Never change a test to make it pass, and never delete one because it fails. A failing
check on the console means the engine or the software model is wrong, and the console
is right. If a check itself is mistaken, say why in the commit that changes it.
See [CONTRIBUTING.md](../CONTRIBUTING.md).

## What CI runs

CI is the machine that runs all of this for every change, so that nobody has to
remember to. `.github/workflows/ci.yml` runs on every push to `develop` or `main` (a
merge is one) and on every pull request into either; a feature branch on its own runs
nothing:

| Job | Commands |
|---|---|
| Format and clippy | `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, syntax checks of the scripts, `tools/check-docs.py`, `tools/size-history.py --self-test` and `check` |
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

## Related chapters

- [Debugging a running game](debugging.md): [frame counters](debugging/counters-and-example.md#frame-counters),
  which every check system begins with, and tools to look at what a failing check
  complains about.
- [Troubleshooting](troubleshooting.md): what a panic, a fault and "no result" look
  like, and what to do.
- [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves):
  the controller's side of a test.
- [A clock that steps one TV frame](display.md#a-clock-that-steps-one-tv-frame) and
  [Random numbers that repeat](time/tweens.md#random-numbers-that-repeat): what makes every
  run the same.
- [Three platforms](PLATFORMS.md): what is the same on a PC, the web and a console,
  and what cannot be promised.
- [Measuring programs](measuring.md): `triangle`, which reads the framebuffer back
  without Bevy, and the programs that exist to be measured on a console.
- [Reference](reference.md): [`FrameStats`](reference.md#framestats),
  [`Color`](reference.md#color), [`Recording`](reference.md#recording),
  [`self_play`](reference.md#self_play).
