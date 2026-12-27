# Your first two programs

Two guided tours of real code, to read right after your first run. `hello` is the smallest
program there is: it prints a line and ends. `quads` is the first picture: rectangles that
move, and a rectangle you steer. Each tour walks through the source in reading order, says
what its checks prove, and ends with small changes to try, each with what happens.

## The `hello` example

The smallest program. Read it before anything else: every game in this book begins with
the same five lines around its `main`.

### What it shows

A program for the console that does one thing: it prints a line of text and says "I am
done, and all went well". It has no picture, no sound and no Bevy. It is the
quickest way to find out whether your tools work, and the best place to see what every
program here is wrapped in.

There is no picture of it: it draws nothing. This is all you see, in the terminal:

```text
hello from rust on the PS2
PS2TEST status=0
pc-test: PASS hello
```

The first line is the program's own. The second is how it reports its result. The third
is the test runner's verdict.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc hello --run` |
| In a browser | `./x web hello --run` |
| On a console | `./x ps2 hello --release --run` |
| Its checks | `./x pc hello --test`, `./x web hello --test`, `./x ps2 hello --release --test` |

`hello` opens no window, even with `--run`: the window belongs to the engine's crate
`bevy_ps2`, which this program does not use. On a PC, `--run` prints the two lines in the
terminal and ends. In a browser, open <http://localhost:8000/?game=hello>: the page
shows what the program printed and, when it has ended, `The program ended (status 0).`
On a console the line arrives in your terminal over the network, through ps2link.

### Controls

None: it prints its lines and ends.

### Its assets

None. The example has no `assets/` folder: there is nothing for it to load.

### A tour of the source

The example is three small files.

**`Cargo.toml`** names the package and what it needs. A *crate* is Rust's word for a
library or a program; `hello` needs just one, `ps2-rt`, the *runtime*: the small layer
that starts a program on each platform and gives it `println!`, files and time.

```toml
[package]
name = "hello"
description = "The smallest program: print a line and report success."

[dependencies]
ps2-rt.workspace = true
```

(`.workspace = true` means "the one the whole repository uses". The file has four more
lines, left out here: three of that kind, for the edition, the version and the licence,
and `publish = false`.)

**`src/lib.rs`** is the program, all of it:

From `examples/hello/src/lib.rs`, lines 1-10:

```rust
//! The smallest PS2 program: print a line and report success.
#![no_std]
use ps2_rt::println;

ps2_rt::entry!(main);

fn main() {
    println!("hello from rust on the PS2");
    ps2_rt::test::finish(0);
}
```

Line by line:

| Line | What it does | Why |
|---|---|---|
| `//! The smallest …` | A comment that describes the whole file | `//!` at the top of a file is its documentation |
| `#![no_std]` | Says: this program does not use Rust's standard library `std` | `std` needs an operating system (files, threads, a terminal), and a PlayStation 2 has none that Rust knows. What is left is `core` (numbers, text, `Option`) and `alloc` (`Vec`, `String`, `Box`) |
| `use ps2_rt::println;` | Brings the runtime's `println!` into the file | Rust's own `println!` is part of `std`. This one writes to wherever text can go: the terminal on a PC, the panel beside the picture in a browser, your terminal through ps2link on a console |
| `ps2_rt::entry!(main);` | Names the function the program starts in | Each platform starts a program in its own way. This one line hides the three ways; see below |
| `fn main() { … }` | The program itself | An ordinary Rust function, with any name you gave to `entry!` |
| `println!("hello …");` | Prints one line | |
| `ps2_rt::test::finish(0);` | Prints `PS2TEST status=0` and ends the program | The number is the program's result: 0 is "passed", anything else "failed". The test runners wait for exactly this line |

**What `entry!` does.** On the console it makes the function the console's loader looks
for. That function first makes a few arrangements (the program gives way to ps2link, so
that the console can always be reset over the network; a crash will be reported; where
the program was started from is noted, so that it finds its files) and then calls your
`main`. Everywhere else it makes a function named `ps2_main`, which is why the game is a
*library* (`lib.rs`) and not a program of its own: something else calls it. In a browser
the page calls it. On a PC the third file does, and the runtime then runs your `main`
on a small stack, sized after the console's:

From `examples/hello/src/main.rs`, lines 1-4:

```rust
//! PC entry point: the game itself is the library (`lib.rs`), shared with the PS2 and the web.
fn main() {
    hello::ps2_main();
}
```

Every example and every game has this same `main.rs`, with its own name in place of
`hello`. You never change it.

**What `finish` does.** It prints the result line and stops the program for good: on a
PC the process ends with that number as its exit status, in a browser the page is told,
and a console, which has nowhere to exit to, sleeps until it is reset. `--test` on all
three platforms reads the program's output, stops at `PS2TEST status=N` and passes if N
is 0. A game that keeps running prints the same line without stopping, as
[`quads`](#the-quads-example) does next.

### What it checks

No named checks. It prints one line and reports success (`ps2_rt::test::finish(0)`):
`--test` passes when the program gets that far. That is still a real test: it proves
that the compiler, the linker and (on a console) the toolchain image and the network
link all work, and that a Rust program starts and prints on that platform.

### Ideas to change

Your very first experiments. Open `examples/hello/src/lib.rs` in an editor, make one
change, save, and run `./x pc hello --test` (a few seconds). Put the file back with
`git checkout examples/hello` when you are done. Every row was run on a PC, on a copy
of the example, and what it says is what that run printed.

| Change | What happens |
|---|---|
| The text: `"hello from rust on the PS2"` to `"my first line on a PlayStation 2"` | The first line printed is yours. `PS2TEST status=0` and `pc-test: PASS hello` as before: the test does not care what you print |
| The one `println!` line to a loop of three lines: `for count in 1..=3 {`, then `println!("hello number {count}");`, then `}` | Three lines, `hello number 1` to `hello number 3`, then `PS2TEST status=0` and `PASS`. `{count}` inside the text is replaced by the value of `count` |
| `finish(0)` to `finish(3)` | `PS2TEST status=3`, then `pc-test: FAIL status=3`, and the command itself ends with status 3. The number you give is the verdict: this is how a program says "I failed" |
| Delete the line `ps2_rt::test::finish(0);` | The line `hello from rust on the PS2` is printed, the program ends, and the runner says `pc-test: TIMEOUT or crash before a result` (the command's status is 124). No result line, no verdict: a test must say that it finished |
| `ps2_rt::test::finish(0);` to `panic!("something went wrong");` | After the hello line: `thread 'game' panicked at …/src/lib.rs:9:5:` and `something went wrong`, then `pc-test: TIMEOUT or crash before a result`. A *panic* is Rust's way to stop at a mistake; it names the file and the line. (On a console and in a browser the runtime prints `PANIC: …` and reports status 101 instead: `panic` in `crates/ps2-rt/src/panic.rs` and `start` in `crates/ps2-rt/src/platform.rs`. That part was read, not run.) |

The loop of the second row, written out:

```text
    for count in 1..=3 {
        println!("hello number {count}");
    }
```

### Uses

No feature's or property's section finds its names in this example.
- **Engine types:** none of `bevy_ps2`: it is written without Bevy. Its crates:
  `ps2-rt`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2.

### Files

`examples/hello/Cargo.toml`, `examples/hello/src/lib.rs` (the program) and
`examples/hello/src/main.rs` (the PC's way in).

### See also

- [First run: a PC](getting-started.md#first-run-a-pc) for what `--test` prints, and
  [Testing](testing.md) for the result line and the test runners.
- [Rust in brief](rust-in-brief.md), if `fn`, `use` or `!` after a name are new to you.
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

## The `quads` example

The first picture. `hello` printed a line; `quads` is the smallest real *game*: it draws,
it moves, it listens to the controller, and it checks itself. It is the program you ran
in [First run: a PC](getting-started.md#first-run-a-pc).

### What it shows

500 small coloured rectangles bounce around the screen, a white marker sits in the
top-left corner, and one larger yellow square waits in the middle for you to steer it. A
filled rectangle is called a *quad* here (from "quadrilateral": four corners); it is the
simplest thing the engine draws ([2D games](2d.md#rectangles)).

Under the picture, `quads` is an ordinary [Bevy](https://bevyengine.org) game: a list of
things with data on them, and a few functions that run once per frame of the TV. This
tour explains just enough of that to read the file; [Bevy in brief](bevy-in-brief.md)
explains it whole, with this same example.

After 150 frames (three seconds on a 50 Hz TV) it checks its timing and its picture,
prints the result, and keeps running.

![About 500 small coloured squares on a dark blue screen, a white marker in the top-left corner, a larger yellow square in the middle](images/examples/quads.png)
*`quads` as it is, at the frame it checks itself.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc quads --run` |
| In a browser | `./x web quads --run` |
| On a console | `./x ps2 quads --release --run` |
| Its checks | `./x pc quads --test`, `./x web quads --test`, `./x ps2 quads --release --test` |

### Controls

| On the controller | On a PC or in a browser | What it does |
|---|---|---|
| Left stick | W A S D | Moves the yellow square |
| D-pad | Arrow keys | Moves it too |
| ✕ | Space | The square is white while you hold it |

Nothing plays by itself: the rectangles bounce on their own, and the square waits for
you. For the first 150 frames (three seconds) the controller is ignored, so that the
picture the checks look at is the same in every run; after that the square is yours.
The keys are the same for every game ([Input](input.md#keyboard-and-mouse)).

### Its assets

None. The example has no `assets/` folder: every rectangle is made in code, with a
position, a size and a colour.

### A tour of the source

All of it is `examples/quads/src/lib.rs`, 223 lines. (`src/main.rs` is the same few
lines as in [`hello`](#the-hello-example).) Read it in this order.

#### 1. The top of the file

From `examples/quads/src/lib.rs`, lines 5-16:

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};

ps2_rt::entry!(main);
```

`#![no_std]` and `ps2_rt::entry!(main);` you know from `hello`. The `use` lines bring in
names from other crates. Bevy is made of many small crates, and a game here names each
one it uses: `bevy_app` (the game's frame loop), `bevy_ecs` (things and their data),
`bevy_input` (the controller), `bevy_math` (`Vec2` is a pair of numbers x and y, `Vec3`
adds z), `bevy_time` and `bevy_transform` (where a thing is). `bevy_ps2` is this
project's own crate: what makes Bevy run on the console, and what draws. The example's
`Cargo.toml` lists the same crates under `[dependencies]`.

#### 2. The numbers you can turn

From `examples/quads/src/lib.rs`, lines 18-26:

```rust
const BOUNCERS: u32 = 500;
const BACKGROUND: Color = Color(12, 16, 40);
const MARKER: Color = Color(255, 255, 255);
const PLAYER: Color = Color(255, 200, 40);
/// Frame at which the automatic checks run. The controller is ignored until then, so the
/// test picture is the same every run.
const CHECK_FRAME: u32 = 150;
/// Checksum of the test picture on a PAL console (640x512).
const PAL_CRC32: u32 = 0x3d83_e41d;
```

A `const` is a value with a name that never changes while the program runs. A `Color` is
three numbers from 0 to 255: red, green, blue. `Color(255, 255, 255)` is white,
`Color(12, 16, 40)` a very dark blue. The last constant is the *checksum* of the picture:
one number worked out from every pixel on the screen, so that two pictures with the same
checksum are, in practice, the same picture. *PAL* is the European TV standard: 640 by
512 pixels, 50 frames a second ([Display options](display.md)).

#### 3. The game's own data

From `examples/quads/src/lib.rs`, lines 28-37:

```rust
/// Pixels moved per frame. Fixed per frame (not per second) so the test picture is the same every run.
#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct Player;

/// Half the size of the area quads bounce in, in pixels.
#[derive(Resource)]
struct Arena(Vec2);
```

In Bevy, each thing in the game is an *entity*, and the data on it are its *components*.
`Velocity` is a component this game invents: how far a rectangle moves each frame.
`Player` is a component with nothing in it, a *marker*: it only tells the one square
you steer from the 501 others. A *resource* is a value there is one of for the whole
game: `Arena` is half the size of the screen.

#### 4. `main`: the app

From `examples/quads/src/lib.rs`, lines 39-48:

```rust
fn main() {
    println!("quads");
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(BACKGROUND))
        .add_systems(Startup, setup)
        .add_systems(Update, (bounce, steer))
        .add_systems(First, checks)
        .run();
}
```

This is the whole plan of the game. A *system* is a function that Bevy calls for you;
`add_systems` says when.

| Line | What it does |
|---|---|
| `App::new()` | Makes an empty Bevy app: no entities, no systems |
| `.add_plugins(Ps2Plugin)` | Adds the engine: the screen, the controller, the clock, drawing and sound. Without it nothing below would run ([Bevy in brief](bevy-in-brief.md#bevys-app-and-ecs-on-the-console)) |
| `.insert_resource(ClearColor(BACKGROUND))` | The colour the screen is wiped with before each frame is drawn |
| `.add_systems(Startup, setup)` | `setup` runs once, before the first frame |
| `.add_systems(Update, (bounce, steer))` | `bounce` and `steer` run every frame |
| `.add_systems(First, checks)` | `checks` runs at the very start of every frame, before anything has moved: it looks at the frame that was just shown |
| `.run()` | Starts the loop: one round of all this per frame of the TV, for ever |

#### 5. `setup`: making 502 entities

From `examples/quads/src/lib.rs`, lines 50-64:

```rust
fn setup(mut commands: Commands, display: Res<Display>) {
    let half = Vec2::new(
        display.screen.width as f32 / 2.0,
        display.screen.height as f32 / 2.0,
    );
    commands.insert_resource(Arena(half));

    // A small pseudo-random generator, so every run spawns the same scene.
    let mut seed = 0x2545_F491u32;
    let mut next = move |range: u32| {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed % range
    };
```

A system gets what it asks for in its parameters. `Commands` is the tool for making and
removing entities. `Res<Display>` reads the engine's `Display` resource: the size of the
screen, 640 by 512 on a PAL console and 640 by 448 on an NTSC one. So `half` is (320,
256) or (320, 224), and it is stored as the `Arena`.

`next` is a tiny random number generator: `next(12)` gives a number from 0 to 11. It
starts from the same `seed` every time, so it gives the same numbers every time: the 500
rectangles are scattered, but identically in every run. That is what lets a test compare
the picture with a known one.

From `examples/quads/src/lib.rs`, lines 65-86:

```rust
    for i in 0..BOUNCERS {
        let size = 8.0 + next(12) as f32;
        let position = Vec3::new(
            next(560) as f32 - 280.0,
            next(400) as f32 - 200.0,
            i as f32 * 0.001,
        );
        let velocity = Vec2::new(next(7) as f32 - 3.0, next(7) as f32 - 3.0);
        let color = Color(
            60 + next(180) as u8,
            60 + next(180) as u8,
            60 + next(180) as u8,
        );
        commands.spawn((
            Quad {
                size: Vec2::splat(size),
                color,
            },
            Transform::from_translation(position),
            Velocity(velocity),
        ));
    }
```

The loop runs 500 times. Each time it picks a size (8 to 19 pixels), a position, a
velocity (−3 to 3 pixels a frame each way) and a colour, and then
`commands.spawn((…))` makes one entity with three components:

- `Quad`: "draw me as a filled rectangle of this size and colour". The engine draws
  every entity that has one. (`Vec2::splat(size)` is a `Vec2` with both numbers the same:
  a square.)
- `Transform`: where the entity is. On a 2D screen **the centre is (0, 0), x grows to
  the right and y upwards, in pixels**. The third number, z, decides what is drawn on
  top: a larger z is in front. Here z is `i * 0.001`, so later rectangles cover
  earlier ones and none shares a z with another.
- `Velocity`: the game's own component, from step 3.

```text
            y = +256 (top of a PAL screen)
               |
x = -320 ------+------ x = +320        z: larger is drawn on top
               | (0, 0)                   bouncers 0 to 0.499
            y = -256                      player 5, marker 10
```

From `examples/quads/src/lib.rs`, lines 87-103:

```rust
    // A fixed marker in the top-left corner, above everything: the picture check looks for it.
    commands.spawn((
        Quad {
            size: Vec2::new(32.0, 16.0),
            color: MARKER,
        },
        Transform::from_xyz(-half.x + 16.0, half.y - 8.0, 10.0),
    ));
    commands.spawn((
        Player,
        Quad {
            size: Vec2::splat(40.0),
            color: PLAYER,
        },
        Transform::from_xyz(0.0, 0.0, 5.0),
    ));
}
```

Two more entities. The marker is 32 by 16 pixels; a `Transform` is the *centre* of a
quad, so half its width in from the left edge and half its height down from the top
puts it exactly in the corner. It has no `Velocity`, so it will never move. The player's
square has the `Player` marker component, sits at the centre, and at z = 5 is in front
of every bouncer (but behind the marker, at 10).

#### 6. `bounce`: one system, 500 entities

From `examples/quads/src/lib.rs`, lines 105-120:

```rust
fn bounce(arena: Res<Arena>, mut quads: Query<(&mut Transform, &mut Velocity, &Quad)>) {
    for (mut transform, mut velocity, quad) in &mut quads {
        let limit = arena.0 - quad.size / 2.0;
        let p = &mut transform.translation;
        p.x += velocity.0.x;
        p.y += velocity.0.y;
        if p.x.abs() > limit.x {
            p.x = p.x.clamp(-limit.x, limit.x);
            velocity.0.x = -velocity.0.x;
        }
        if p.y.abs() > limit.y {
            p.y = p.y.clamp(-limit.y, limit.y);
            velocity.0.y = -velocity.0.y;
        }
    }
}
```

A `Query` asks for entities by their components: "every entity that has a `Transform`,
a `Velocity` and a `Quad`". That is the 500 bouncers and nothing else: the marker and
the player have no `Velocity`, so this system never sees them. For each one it adds the
velocity to the position, and where the rectangle's edge would pass the edge of the
screen (`limit` is the arena less half the rectangle) it puts it back inside and turns
that direction round. Nothing here draws: the engine draws every `Quad` at its
`Transform` after the systems have run.

#### 7. `steer`: the controller

From `examples/quads/src/lib.rs`, lines 122-136:

```rust
fn steer(
    gamepads: Query<&Gamepad>,
    time: Res<Time>,
    stats: Res<FrameStats>,
    arena: Res<Arena>,
    mut player: Query<(&mut Transform, &mut Quad), With<Player>>,
) {
    if stats.frame <= CHECK_FRAME {
        return;
    }
    let (Some(gamepad), Ok((mut transform, mut quad))) =
        (gamepads.iter().next(), player.single_mut())
    else {
        return;
    };
```

The controller is an entity too, with a `Gamepad` component that the engine fills in
each frame. `With<Player>` narrows the second query to the one entity with the marker.
The first `if` is what makes the controller wait for the checks: `FrameStats` is the
engine's count of frames. The `let … else` says: take the first controller and the one
player; if either is missing (no controller plugged in), do nothing this frame.

From `examples/quads/src/lib.rs`, lines 137-155:

```rust
    let mut direction = gamepad.left_stick();
    if direction.length_squared() < 0.1 {
        direction = Vec2::ZERO; // ignore a stick that does not rest exactly at the centre
    }
    direction.x += gamepad.pressed(GamepadButton::DPadRight) as i32 as f32
        - gamepad.pressed(GamepadButton::DPadLeft) as i32 as f32;
    direction.y += gamepad.pressed(GamepadButton::DPadUp) as i32 as f32
        - gamepad.pressed(GamepadButton::DPadDown) as i32 as f32;
    // Speed in pixels per second: the same on 50 Hz and 60 Hz consoles.
    let step = direction * 240.0 * time.delta_secs();
    let limit = arena.0 - quad.size / 2.0;
    transform.translation.x = (transform.translation.x + step.x).clamp(-limit.x, limit.x);
    transform.translation.y = (transform.translation.y + step.y).clamp(-limit.y, limit.y);
    quad.color = if gamepad.pressed(GamepadButton::South) {
        MARKER
    } else {
        PLAYER
    };
}
```

`left_stick()` is a `Vec2` from −1 to 1 each way. A worn stick does not rest exactly at
zero, so a small tilt is ignored. `pressed(…) as i32 as f32` turns "is this button
down" into 1 or 0, so right minus left is −1, 0 or 1. `GamepadButton::South` is Bevy's
name for the lowest of the four face buttons: ✕ on this controller.

Look at the speed: `240.0 * time.delta_secs()`. `delta_secs()` is the time one frame
takes: 0.02 seconds at 50 frames a second. So the square moves 240 pixels a *second*,
whatever the TV. The bouncers do it the other way on purpose (so many pixels a *frame*):
that keeps the test picture identical, at the price of bouncing a fifth faster on a
60 Hz TV. In your own games, do as `steer` does.

#### 8. `checks`: the game tests itself

From `examples/quads/src/lib.rs`, lines 157-170:

```rust
/// Runs once, at the start of frame `CHECK_FRAME`, looking at the frame just shown.
fn checks(
    stats: Res<FrameStats>,
    time: Res<Time>,
    display: Res<Display>,
    gamepads: Query<&Gamepad>,
    quads: Query<&Quad>,
) {
    if stats.frame != CHECK_FRAME {
        return;
    }
    let mut t = Checks::new();
    let hz = if display.screen.height == 512 { 50 } else { 60 };
    let period = 1_000_000 / hz;
```

This system runs every frame like the others, and returns at once on every frame but
one. On frame 150 it prints a line of figures and then makes its checks. Each
`t.check("name", condition)` prints `ok` or `FAIL` with the name, and counts:

From `examples/quads/src/lib.rs`, lines 181-184:

```rust
    t.check(
        "all quads are drawn",
        stats.quads == BOUNCERS + 2 && quads.iter().count() as u32 == stats.quads,
    );
```

The last checks read the picture back from the (real or modelled) graphics chip:

From `examples/quads/src/lib.rs`, lines 208-223:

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
    t.report(); // the test runner stops here; the game keeps running
}
```

`Snapshot::take` copies what is on the screen. `snap.pixel(x, y)` reads one pixel, and
here the coordinates are the *screen's*: (0, 0) is the top-left pixel and y grows
downwards, unlike a `Transform`. `snap.crc32()` is the checksum of the whole picture; the
program prints it, and on a PAL screen compares it with `PAL_CRC32`. `t.report()` prints
the totals and the `PS2TEST status=N` line you met in `hello`, with N the number of
failed checks, and returns: the game goes on.

**The reference checksum is `0x3d83e41d`.** The unchanged example prints it on a PC, in
a browser and on a PAL console alike. As soon as you change anything that can be seen at
frame 150, your copy prints another number, and "picture is identical to the reference"
fails. That is not a mistake of yours: it is the check doing its work. It tells you the
picture changed.

### What it checks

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

What each one proves:

| Check | What it proves |
|---|---|
| all quads are drawn | The engine drew 502 quads in the last frame (`FrameStats::quads`), and the game has exactly that many entities with a `Quad`: nothing was lost between the game and the screen |
| frame work fits the frame period | Only on a console (the eighth `.check(`): all of the frame's work took less than the 20 000 microseconds a 50 Hz frame lasts, so the game holds full speed. A PC is a different machine, so the time means nothing there |
| one frame per vertical blank | The time between two frames was within half a millisecond of the TV's: the loop runs once per frame of the TV, no faster and no slower. (The *vertical blank* is the pause between two pictures of a TV.) |
| Time matches the frame count | After 150 frames Bevy's clock stands at 3 seconds (2.5 at 60 Hz), give or take 0.3: `Time` counts real time |
| Time delta is one frame | `time.delta_secs()` is one frame's time, 0.02 seconds, give or take 0.002: speeds multiplied by it are right |
| marker is on top at the top-left corner | The pixels (4, 4) and (30, 14) are white: the corner of the screen is where the game thinks it is, and z = 10 really is in front of every bouncer that passes |
| player square is at the centre | The pixel in the middle is the player's yellow: (0, 0) is the centre, z = 5 is in front of the bouncers, and the controller was ignored |
| picture is identical to the reference | Only at 50 Hz: every pixel is what a real console drew. This is the check that lets a PC stand in for the console |

### Ideas to change

Your first experiments with a picture. For each: open `examples/quads/src/lib.rs`, make
the one change, save, and run `./x pc quads --test` to see what the checks say, or
`./x pc quads --run` (or `./x web quads --run`) to look at it. Put the file back with
`git checkout examples/quads` before the next one. Every row but one (it says so) was
run on a PC, on a copy of the example; the pictures are of the changed program at
frame 150.

Unchanged, the example passes its 7 checks and prints `framebuffer crc32 = 0x3d83e41d`.

![The unchanged example: about 500 small squares all over the screen](images/getting-started/quads-before.png)
*Before: `quads` as it is, at frame 150.*

| Change | What you see | What the checks report |
|---|---|---|
| `const BOUNCERS: u32 = 500;` to `50` | A nearly empty screen: 50 rectangles, the marker and the square | The first line says `52 quads`. "all quads are drawn" still passes, because it compares with `BOUNCERS + 2`. `framebuffer crc32 = 0xa665386b`, and "picture is identical to the reference" fails: 6 passed, 1 failed |
| `const BACKGROUND: Color = Color(12, 16, 40);` to `Color(90, 20, 20)` | A dark red background instead of dark blue | Only the picture check fails (crc `0xc85be5be`) |
| `let size = 8.0 + next(12) as f32;` to `30.0 + next(12) as f32` | Rectangles of 30 to 41 pixels: they cover nearly all of the background | Still `502 quads`. Only the picture check fails (crc `0x5e5a3133`) |
| `.add_systems(Update, (bounce, steer))` to `.add_systems(Update, steer)` | Nothing moves. The rectangles stand where `setup` put them: in a block 560 pixels wide and 400 high, which shows the ranges of `next(560)` and `next(400)` | Only the picture check fails (crc `0x22b9803d`). The compiler warns that `bounce` and the field of `Velocity` are never used: a warning does not stop the build |
| `const CHECK_FRAME: u32 = 150;` to `300` | In the window: the square takes six seconds, not three, to listen to you | The line of figures starts `frame 300` and says `Time 6.0… s`. "Time matches the frame count" passes (it works the expected time out from `CHECK_FRAME`). The rectangles have moved on, so the picture check fails (crc `0x082422d1`) |
| In `steer`: `direction * 240.0 * time.delta_secs()` to `480.0` | The square moves twice as fast, 480 pixels a second | All 7 checks still pass, with the reference checksum: `steer` returns before this line until frame 150 is over, so nothing the checks see has changed. (This row was read from `steer` in `examples/quads/src/lib.rs`, not run.) |

![Only 50 small squares on the dark blue screen](images/getting-started/quads-50.png)
*After the first row: `BOUNCERS` is 50.*

![The same squares on a dark red background](images/getting-started/quads-background.png)
*After the second row: another `BACKGROUND`.*

![Large squares that cover nearly the whole screen](images/getting-started/quads-big.png)
*After the third row: sizes from 30 to 41 pixels.*

![The squares stand in a block in the middle, with an empty border round it](images/getting-started/quads-still.png)
*After the fourth row: without `bounce`, everything stays where `setup` put it.*

Three more, each of which makes one of the other checks fail on purpose. They show what
those checks guard:

| Change | What you see | What the checks report |
|---|---|---|
| The player's `Transform::from_xyz(0.0, 0.0, 5.0)` to `(100.0, 0.0, 5.0)` | The square starts 100 pixels right of the middle | "player square is at the centre" fails, and the picture check: 5 passed, 2 failed, `PS2TEST status=2` |
| The same line to `(0.0, 0.0, -1.0)` | Rectangles now pass *in front of* the square: its z is below theirs | "player square is at the centre" happens to pass (no rectangle covers the middle pixel at frame 150); the picture check fails (crc `0x17f46690`). A check of one pixel proves less than a checksum |
| The marker's `size: Vec2::new(32.0, 16.0),` to `Vec2::new(16.0, 16.0)` | A marker half as wide, no longer touching the left edge (its centre did not move) | "marker is on top at the top-left corner" fails, and the picture check: 5 passed, 2 failed |

One experiment needs no change to the file. `PS2_REGION=ntsc ./x pc quads --test` runs
the same program for the other TV standard: the line of figures says `period 16666 us
(60 Hz)` and `Time 2.502 s`, the checksum is another (`0xaf97683e`, a picture of 448
lines), and the run ends `6 passed, 0 failed`: the picture check is only made at 50 Hz
(`if hz == 50` in `checks`).

### Uses

| Feature or property | Where in this example |
|---|---|
| [Rectangles](2d.md#rectangles) | `Quad` at `src/lib.rs` line 79 |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 42 |
| [Frame counters](debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 125 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 123; `GamepadButton` at line 141 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 168 |
- **Engine types:** [`ClearColor`](reference.md#clearcolor),
  [`Color`](reference.md#color), [`Display`](reference.md#display),
  [`FrameStats`](reference.md#framestats), [`Ps2Plugin`](reference.md#ps2plugin),
  [`Quad`](reference.md#quad). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

### Console status

Passed on a real PlayStation 2. There it runs one check more than on a PC, "frame work
fits the frame period".

### Files

`examples/quads/src/lib.rs` (the game), `examples/quads/src/main.rs` (the PC's way in)
and `examples/quads/Cargo.toml`.

### See also

- [Bevy in brief](bevy-in-brief.md) explains entities, components, systems and
  resources with this example's code.
- [2D games](2d.md#rectangles): everything about `Quad`, and sprites, text and tile maps
  after it.
- [Input](input.md): the controller. [Testing](testing.md): checks like these in your
  own game.
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
