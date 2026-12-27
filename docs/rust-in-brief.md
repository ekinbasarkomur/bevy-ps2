# Rust in brief, for game makers

Games here are written in **Rust**. This page teaches only the Rust you need to read the
examples and write a game with this engine. Each idea is shown twice: first in a few
lines made up to be as small as possible, then as it stands in one of the engine's
examples. It is not a full course:
[The Rust Programming Language](https://doc.rust-lang.org/book/) (free, online) is the
place for that, when you want more.

**At the end of this page you will know** what a crate and Cargo are; how to write
functions, variables, structs and enums; what `match`, `Option`, references and
borrowing are; what `#[derive(...)]` and `println!` mean; what `#![no_std]` at the
top of every game is, and what it changes for you (very little); and what the compiler's
most common complaints mean.

If you have written a little of any language (Python, JavaScript, C#, Lua), you have
all you need. Read [Getting started](getting-started.md) first, so that you can run the
examples this page quotes; the tours of
[`hello`](first-programs.md#the-hello-example) and
[`quads`](first-programs.md#the-quads-example) walk through two of them whole.

**The code on this page.** A block under a line "From `examples/…`" is copied from that
file, and a tool checks that it still is. The other blocks are made up for this page;
every one of them was compiled and run, and does what the text beside it says. They
use Rust's standard `println!`; in a game you write one more line first, as
[`no_std`](#no_std-why-and-what-it-changes) explains.

On this page: [crates and Cargo](#crates-and-cargo) · [functions](#functions) ·
[variables](#variables-let-and-mut) · [numbers](#numbers-and-their-types) ·
[structs](#structs-your-own-types) · [enums and match](#enums-and-match) ·
[`Option`](#option-something-or-nothing) ·
[references and borrowing](#references-and-borrowing) ·
[lists and text](#lists-and-text-vec-and-string) ·
[traits and derive](#traits-and-derive) · [closures](#closures-a-function-written-in-place) ·
[macros](#macros-you-will-meet) · [`use` and modules](#use-and-modules) ·
[`no_std`](#no_std-why-and-what-it-changes) ·
[when the compiler says no](#when-the-compiler-says-no) ·
[where you will meet this in the examples](#where-you-will-meet-this-in-the-examples).

## Crates and Cargo

Nobody writes a game from nothing: you build on code that others wrote. Rust's unit of
shared code is the **crate**: a library, or a program, with its own name. Bevy is a
group of crates (`bevy_ecs`, `bevy_app`, ...); this engine is a few more (`bevy_ps2`,
`ps2-rt`, ...); **your game is a crate too**.

**Cargo** is Rust's build tool. It reads a crate's `Cargo.toml`, fetches the crates it
needs from [crates.io](https://crates.io) (Rust's public package library), and
compiles everything. This is a whole game's list of ingredients:

From `examples/quads/Cargo.toml`, lines 1-19:

```toml
[package]
name = "quads"
description = "A Bevy game loop: 500 bouncing quads and a square on the controller."
edition.workspace = true
version.workspace = true
license.workspace = true
publish = false

[dependencies]
ps2-rt.workspace = true
ps2-gs.workspace = true
bevy_ps2.workspace = true
bevy_app = { version = "0.20", default-features = false }
bevy_ecs = { version = "0.20", default-features = false }
bevy_time = { version = "0.20", default-features = false }
bevy_input = { version = "0.20", default-features = false }
bevy_transform = { version = "0.20", default-features = false }
bevy_math = { version = "0.20", default-features = false }
```

`[package]` describes the game itself, and `[dependencies]` lists the crates it uses.
`.workspace = true` means "the one the whole repository agrees on": the three crates
written that way are the engine's own. `default-features = false` switches off the
parts of Bevy that need a full operating system
([Bevy in brief](bevy-in-brief.md#what-of-bevy-runs-on-the-console) says which parts
are left). `publish = false`
keeps the game from being sent to crates.io by accident.

You rarely call Cargo yourself here: `./x pc quads` runs it with the right settings for
each platform ([Getting started](getting-started.md#the-six-modes)). A game's code is in
its `src/` folder, in two files. `lib.rs` is the game. `main.rs` only starts it on a PC,
and is the same in every game but for the name:

From `examples/quads/src/main.rs`, lines 1-4:

```rust
//! PC entry point: the game itself is the library (`lib.rs`), shared with the PS2 and the web.
fn main() {
    quads::ps2_main();
}
```

`quads::ps2_main()` reads "the function `ps2_main` of the crate `quads`". You do not
write that function: the line `ps2_rt::entry!(main);` in `lib.rs` makes it
([the tour of `hello`](first-programs.md#a-tour-of-the-source) says how). `./x new`
writes both files for [your own game](getting-started.md#your-own-game).

## Functions

A function is a named piece of work: it takes values in, and may give one back.

```rust
fn double(x: u32) -> u32 {
    x * 2
}
```

`fn` starts a function; `x: u32` is a parameter and its type (`u32` is a whole number,
see [numbers](#numbers-and-their-types)); `-> u32` is the type it gives back. The last
line, written **without a semicolon**, is the value given back: `double(4)` is 8.
`return x * 2;` would do the same, and is the way to leave a function early.

A function that gives nothing back has no `->`:

```rust
fn greet(name: &str) {
    println!("hello, {name}");
}
```

`greet("bat")` prints `hello, bat`. `&str` is a piece of text that the function only
looks at; the `&` is explained under
[references and borrowing](#references-and-borrowing).

In this engine most of your functions are Bevy *systems*: functions that Bevy calls
every frame, and whose parameters say what they want to see of the game
([Bevy in brief](bevy-in-brief.md#systems-and-queries)). They are written exactly like
these two.

## Variables: `let` and `mut`

```rust
let lives = 3; // cannot change
let mut score = 0; // can change: "mut" for mutable
score += 10;
let speed: f32 = 4.0; // the type written out
```

`let` gives a value a name. The name cannot be given another value unless you say `mut`:
`score` is 10 after the third line, and `lives += 1;` would not compile. It sounds
strict, and it is useful: when you read `let lives = 3;`, you know `lives` is 3
everywhere below. `//` starts a comment, to the end of the line.

Rust works out most types by itself (`3` is a whole number, `4.0` a float), and you
write them only where it cannot tell, or where you want to be clear.

A value that is fixed for the whole program is a **constant**: `const`, a name in
capitals, and the type always written out. The examples keep every number worth turning
in constants at the top of the file:

From `examples/quads/src/lib.rs`, lines 18-21:

```rust
const BOUNCERS: u32 = 500;
const BACKGROUND: Color = Color(12, 16, 40);
const MARKER: Color = Color(255, 255, 255);
const PLAYER: Color = Color(255, 200, 40);
```

Change 500 to 50 and the game has 50 bouncing squares:
[the tour of `quads`](first-programs.md#ideas-to-change-1) lists what each of these
does when you change it.

## Numbers and their types

Rust makes you say how large a number is, because the machine has to know: a
PlayStation 2 has 32 MiB of memory, and a number that takes 1 byte is not one that
takes 8.

| Type | Holds | Used for, in a game |
|---|---|---|
| `u8` | 0 to 255 | A colour's red, green or blue: `Color(255, 200, 40)` |
| `u32` | 0 to about 4 billion | Counts, scores, frame numbers |
| `i32` | about −2 billion to 2 billion | Whole numbers that can be negative |
| `usize` | an index or a length | `list.len()`, `list[i]`. 4 bytes on a PS2 and in a browser, 8 on a PC |
| `f32` | a float of 4 bytes | Positions, speeds, angles, time |
| `f64` | a float of 8 bytes | **Avoid**: the PS2 has no hardware for it ([why](ps2-explained.md#the-fpu-floats-but-not-quite-like-a-pcs)) |
| `bool` | `true` or `false` | "is this button held?" |

Rust never mixes number types silently. To multiply a count by a float, convert it with
`as`:

```rust
let coins: u32 = 7;
let width = coins as f32 * 16.0; // 112.0
```

Without `as f32` the second line does not compile
([the message](#when-the-compiler-says-no)). `as` never fails, it fits the number as
well as it can: `3.9 as u32` is 3 (the fraction is cut off), `-1.0 as u32` is 0, and
`300 as u8` is 44 (what is left after taking out 256). The examples do it all the time,
because the screen's size is in whole pixels and positions are floats:

From `examples/quads/src/lib.rs`, lines 51-54:

```rust
let half = Vec2::new(
    display.screen.width as f32 / 2.0,
    display.screen.height as f32 / 2.0,
);
```

`display.screen.width` is a `u32` (640); `as f32` makes it 640.0 before it is halved.

In a debug build (what `./x` makes without `--release`), a whole number that overflows
(a `u8` at 255 plus 1) stops the program with the message `attempt to add with
overflow` instead of wrapping round to 0. That catches mistakes early. Where you mean
"stop at the end", say so: `255u8.saturating_add(1)` is 255, and
`health.saturating_sub(damage)` never goes below 0.

## Structs: your own types

A game is full of things with several values each: an enemy has a name, health and a
speed. A **struct** puts such values together under one name:

```rust
struct Enemy {
    name: &'static str,
    health: u32,
    speed: f32,
}
```

Each line is a *field*: its name and its type. (`&'static str` is text written in the
program itself, such as `"bat"`.) Make one by giving every field, and read a field with
a dot:

```rust
let mut bat = Enemy { name: "bat", health: 10, speed: 2.5 };
bat.health -= 4;
println!("the {} has {} left", bat.name, bat.health);
```

This prints `the bat has 6 left`. Functions that belong to a type go in an `impl` block;
they are called *methods*. `&self` means "this one, to look at"; `&mut self` means "this
one, to change":

```rust
impl Enemy {
    fn hit(&mut self, damage: u32) {
        self.health = self.health.saturating_sub(damage); // stops at 0
    }

    fn is_dead(&self) -> bool {
        self.health == 0
    }
}
```

Call them with a dot: after `bat.hit(4);` the bat has 2 left and `bat.is_dead()` is
`false`; after `bat.hit(40);` it has 0, not a number below zero, and `bat.is_dead()` is
`true`.

The same three things in a real game, the race of `rally`:

From `examples/rally/src/lib.rs`, lines 52-71:

```rust
/// The state of the race.
#[derive(Resource, Default)]
struct Race {
    /// Seconds since the countdown began; the race starts at [`COUNTDOWN`].
    clock: f32,
    /// The whole second of the countdown last announced with a beep.
    announced: i32,
    /// The player's place when they finished (1 = won).
    result: Option<usize>,
}

impl Race {
    fn started(&self) -> bool {
        self.clock >= COUNTDOWN
    }
    /// Seconds of racing so far.
    fn time(&self) -> f32 {
        (self.clock - COUNTDOWN).max(0.0)
    }
}
```

A struct of three fields and two methods that only look (`&self`). The lines starting
with `///` are comments that document what follows them. `#[derive(...)]` is explained
under [traits and derive](#traits-and-derive), and `Option<usize>` under
[`Option`](#option-something-or-nothing). With `COUNTDOWN` at 3.0, `race.time()` is 0.0
for the first three seconds and counts up from there: `.max(0.0)` keeps it from being
negative during the countdown.

A struct can also have unnamed fields, numbered `.0`, `.1`, and it can have no fields at
all:

```rust
struct Score(u32);

let mut score = Score(0);
score.0 += 1;
```

The first kind wraps one value to give it a name of its own, the second is a mere label.
`quads` has one of each:

From `examples/quads/src/lib.rs`, lines 28-33:

```rust
/// Pixels moved per frame. Fixed per frame (not per second) so the test picture is the same every run.
#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct Player;
```

`Velocity` holds one `Vec2` (two floats, `x` and `y`), read as `velocity.0.x`. `Player`
holds nothing: it only marks which square is the player's. The engine's
`Color(255, 200, 40)` is a struct of the first kind, with three `u8`s.

## Enums and `match`

Some values are one of a few choices: a game is on its title screen, or being played, or
over. An **enum** is a type that is *one of* a fixed list of choices. Each choice can
carry its own data:

```rust
enum State {
    Title,
    Playing { level: u32 },
    GameOver,
}
```

`match` does something different for each choice, and the compiler checks that you
forgot none:

```rust
fn describe(state: &State) -> &'static str {
    match state {
        State::Title => "press START",
        State::Playing { level: 1 } => "the first level",
        State::Playing { .. } => "a later level",
        State::GameOver => "game over",
    }
}
```

Each line of a `match` is a *pattern*, `=>`, and what to do. The first pattern that fits
wins: `describe(&State::Playing { level: 1 })` is `"the first level"`, and with
`level: 4` it is `"a later level"`, because `{ .. }` means "whatever the fields are".
`_` alone is the pattern for "anything else". Add a fourth choice to `State` later, and
every `match` that does not handle it becomes an error: the compiler shows you each
place to change.

`bricks`, a bat-and-ball game, keeps what is going on in such an enum, and its three
lines of text in another (the names in `#[derive(..)]` are the subject of
[States](bevy-in-brief.md#states-one-screen-at-a-time)):

From `examples/bricks/src/lib.rs`, lines 113-123:

```rust
/// What the game is doing: its state machine. A change asked for with
/// `NextState<Phase>` is made at the start of the next frame.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Phase {
    /// The ball rides on the bat until it is served.
    #[default]
    Serve,
    Play,
    Lost,
    Cleared,
}
```

From `examples/bricks/src/lib.rs`, lines 105-111:

```rust
/// The three lines of text.
#[derive(Component)]
enum Label {
    Score,
    Lives,
    Message,
}
```

The system that writes the text is a `match` inside a `match`:

From `examples/bricks/src/lib.rs`, lines 439-452:

```rust
/// Rewrites the text. Runs when what it shows has changed: the score or the phase.
fn labels(game: Res<Game>, phase: Res<State<Phase>>, mut labels: Query<(&Label, &mut Text)>) {
    for (label, mut text) in &mut labels {
        text.text = match label {
            Label::Score => format!("SCORE {:04}", game.score),
            Label::Lives => format!("LIVES {}", game.lives),
            Label::Message => match phase.get() {
                Phase::Serve => "X: SERVE".into(),
                Phase::Play => "".into(),
                Phase::Lost => "THE NIGHT WINS - START: AGAIN".into(),
                Phase::Cleared => "ALL LIGHTS OUT - START: AGAIN".into(),
            },
        };
    }
```

For each of the three lines of text, the outer `match` asks which line it is, and the
inner one, for the message line, asks what phase the game is in (`phase.get()`). A `match` is a value,
so its result can be stored: here it becomes the new `text.text`. `format!` makes text
with values put in ([macros](#macros-you-will-meet)), and `.into()` turns the fixed text
`"X: SERVE"` into the `String` that a `Text` holds. `(label, mut text)` takes apart a
*tuple*: a few values in brackets, travelling together without a struct.

`if` is a value in the same way. `quads` chooses a number with it (line 169):
`let hz = if display.screen.height == 512 { 50 } else { 60 };`.

## `Option`: something, or nothing

Rust has no `null`, the "nothing here" value that crashes programs in other languages
when it is used by mistake. A value that may be missing is an `Option`: either
`Some(value)` or `None`. It is an enum like the ones above, and you have to look inside
before you use it:

```rust
fn first_even(numbers: &[u32]) -> Option<u32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

match first_even(&[3, 8, 5]) {
    Some(n) => println!("found {n}"),
    None => println!("none"),
}
```

`&[u32]` is a borrowed list of `u32`s, and `n % 2` is what is left when `n` is divided
by 2. The `match` prints `found 8`; for `&[3, 5]` it would print `none`. `Option<u32>`
reads "a `u32`, or nothing": in `rally` above, `result: Option<usize>` is the player's
place, and `None` until they finish.

Two short forms you will see all the time in the examples:

```rust
if let Some(n) = first_even(&[3, 8, 5]) {
    println!("found {n}");
}

let Some(n) = first_even(&[3, 8, 5]) else {
    return; // nothing found: leave the function
};
println!("found {n}");
```

`if let` runs its block only when the pattern fits. `let ... else` is the other way
round: when the pattern does not fit it runs the `else` block, which must leave the
function; below it, `n` is an ordinary `u32`. That is how a Bevy system says "if there
is no player, there is nothing to do":

From `examples/bricks/src/lib.rs`, lines 289-291:

```rust
    let Ok((bat, actions, mut wish)) = bats.single_mut() else {
        return;
    };
```

`bats.single_mut()` answers with the one bat, if there is exactly one. With none, the
system returns at once, every frame, instead of crashing. (It answers with a `Result`, the
next paragraph's subject, so the pattern is `Ok(..)` and not `Some(..)`.)

**`Result`** is the same idea for things that can fail: `Ok(value)` or `Err(error)`.
Loading a file gives one, because the file may be missing:

From `examples/hopper/src/lib.rs`, lines 196-200:

```rust
let level = scenes.load_level("Pond", &mut display, &mut meshes);
let hopper = scenes.load("characters/CH_Hopper.scn", &mut display, &mut meshes);
let (Ok(level), Ok(hopper)) = (level, hopper) else {
    panic!("could not load the level or the character: {level:?} {hopper:?}");
};
```

Each of the first two lines gives a `Result`. The third takes both apart at once: when
both are `Ok`, `level` and `hopper` are from then on the two loaded scenes' ids.
When either is an `Err`, the game cannot go on, and `panic!` stops it with a message
that names what was missing. Never ignore a `Result`: the compiler warns when you do.

## References and borrowing

This is the one idea in Rust that is new to most people. Here it is in one picture.

> A value is a **whiteboard**. Its *owner* is the variable that holds it. You can lend
> it out in two ways: to **any number of people who only read it** (`&value`), or to
> **one person who writes on it** (`&mut value`), while nobody else looks. Never both
> at once.

```rust
fn total(scores: &[u32]) -> u32 {
    scores.iter().sum() // only reads
}

fn reset(scores: &mut Vec<u32>) {
    scores.clear(); // writes
}

let mut scores = vec![10, 20, 30];
let sum = total(&scores); // lend it to read
reset(&mut scores); // lend it to write
```

After this `sum` is 60 and `scores` is empty. The `&` in front of a type means "a
borrowed look at", `&mut` "a borrowed hand on"; a value lent this way is called a
*reference*. The compiler checks the rule above at every line. If one part of the code
could change a list while another part is walking through it, the program does not
compile, so that kind of bug never reaches a console.

Why lend at all? Because the other way to hand a value to a function is to give it
away:

```rust
let a = vec![1, 2, 3];
let b = a; // moved: `a` cannot be used below
let c = b.clone(); // a second list; `b` is still usable
```

- `let b = a;` *moves* a `Vec` or a `String` from `a` to `b`; `a` cannot be used after
  that. `.clone()` makes a real copy when you need two. Small plain values (numbers,
  `bool`, and types marked `Copy`) are copied instead of moved.
- A value is freed when its owner goes away. There is no garbage collector, and nothing
  to free by hand.

Bevy reads the same two marks. What a system borrows says what it will do:

From `examples/quads/src/lib.rs`, lines 105-118:

```rust
fn bounce(arena: Res<Arena>, mut quads: Query<(&mut Transform, &mut Velocity, &Quad)>) {
    for (mut transform, mut velocity, quad) in &mut quads {
        let limit = arena.0 - quad.size / 2.0;
        let p = &mut transform.translation;
        p.x += velocity.0.x;
        p.y += velocity.0.y;
        // ...
    }
}
```

`&mut Transform` and `&mut Velocity`: this system changes where each square is and how
it moves. `&Quad`: it only reads the square's size. Inside, `let p = &mut
transform.translation;` borrows the position to write on, under a shorter name: `p.x +=
...` moves the square itself, not a copy.
[Systems and queries](bevy-in-brief.md#systems-and-queries) explains the rest of the
function.

## Lists and text: `Vec` and `String`

A `Vec` is a list that can grow, and a `String` is text that can.

```rust
let mut names: Vec<&str> = Vec::new(); // an empty list
names.push("bat");
names.push("slime");
for name in &names {
    println!("{name}");
}
println!("{} enemies", names.len());

let label = format!("SCORE {}", 120); // a new String: "SCORE 120"
```

This prints `bat`, `slime` and `2 enemies`. `Vec<&str>` reads "a list of texts": the
type of the items goes between `<` and `>`. `for x in &list` walks through a list;
`for i in 0..5` counts 0, 1, 2, 3, 4. A list of fixed length is an *array*, written
`[u32; 3]`: three `u32`s, no more and no fewer.

Both `Vec` and `String` take memory from the [heap](glossary.md#hardware) each time
they grow. In code that runs every frame, avoid making new ones without need
([Performance](performance.md#game-code)). `bumps` says so in its own code:

From `examples/bumps/src/lib.rs`, lines 87-107:

```rust
/// The yard's collision: what never changes, the door, and the two put together.
#[derive(Resource)]
struct Yard {
    fixed: Vec<[Vec3; 3]>,
    door: Vec<[Vec3; 3]>,
    collision: Collision,
    door_open: bool,
}

impl Yard {
    /// Collision is not edited in place: when the door moves, it is built again from
    /// the triangles. That allocates, which is fine now and then, not every frame.
    fn rebuild(&mut self, door_open: bool) {
        let mut triangles = self.fixed.clone();
        if !door_open {
            triangles.extend_from_slice(&self.door);
        }
        self.collision = Collision::from_triangles(triangles);
        self.door_open = door_open;
    }
}
```

`Vec<[Vec3; 3]>` is a list of triangles: each item is an array of three points.
`self.fixed.clone()` makes a second list, because the first must be kept for the next
time. `&self.door` lends the door's triangles to be copied onto its end. And
`Collision::from_triangles(triangles)` takes the new list for good, a move: `triangles`
is not used after that line.

## Traits and derive

A **trait** is a list of abilities a type can have: `Clone` (can be copied with
`.clone()`), `Copy` (is copied instead of moved), `Debug` (can be printed with `{:?}`),
`PartialEq` (can be compared with `==`), `Default` (has a starting value,
`Type::default()`), or Bevy's `Component` (can be part of an entity).

For many traits Rust can write the code for you. That is what `#[derive(...)]`
above a type means:

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f32,
    y: f32,
}

let a = Point { x: 1.0, y: 2.0 };
let b = a; // Copy: a is still usable
println!("{:?} {}", b, a == b); // Point { x: 1.0, y: 2.0 } true
```

Take `Copy` out of the list and `a == b` no longer compiles, because `a` was moved; take
`Debug` out and `{:?}` does not; take `PartialEq` out and `==` does not.

In this engine you will mostly write `#[derive(Component)]` and
`#[derive(Resource)]`, which make a struct usable by Bevy
([Components](bevy-in-brief.md#components), [Resources](bevy-in-brief.md#resources)).
Some of Bevy's traits ask for others first, which gives long lists:

From `examples/menu/src/lib.rs`, lines 59-67:

```rust
/// Which screen is open.
#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Screen {
    #[default]
    Title,
    Options,
    Game,
    Paused,
}
```

`States` is Bevy's ([States](bevy-in-brief.md#states-one-screen-at-a-time)), and it
asks for `Clone`, `PartialEq`, `Eq`, `Hash` and `Debug`. `#[default]` marks the choice
that `Default` gives: the game starts on the title screen. You do not have to remember the list: leave one out, and the
compiler names it.

## Closures: a function written in place

A **closure** is a small function without a name, written where it is used: its
parameters between two `|`, then its body. Unlike a function it can use the variables
around it. `quads` makes its own random numbers with one:

From `examples/quads/src/lib.rs`, lines 57-64:

```rust
// A small pseudo-random generator, so every run spawns the same scene.
let mut seed = 0x2545_F491u32;
let mut next = move |range: u32| {
    seed ^= seed << 13;
    seed ^= seed >> 17;
    seed ^= seed << 5;
    seed % range
};
```

`next` is now something to call: `next(12)` gives a number from 0 to 11, a different one
each time, because each call stirs `seed`. `move` gives `seed` to the closure for good.
(`0x` starts a number in base 16; the `_` in it is only for the eye; the `u32` at its
end is its type; `^=`, `<<` and `>>` work on its bits.) You will meet shorter closures
as arguments, as in `.unwrap_or_else(|error| panic!("level.csv: {error:?}"))` in
`examples/tiles/src/lib.rs`: "if this failed, call this with the error".

## Macros you will meet

A name with a `!` is a **macro**: code that writes code when the program is compiled.
Macros can do what functions cannot, such as taking any number of arguments. You use
them like functions:

| Macro | What it does |
|---|---|
| `println!("x = {}", x)` | Prints a line: to the terminal on a PC, beside the picture in a browser, and to your terminal through ps2link on a console ([Debugging](debugging.md)) |
| `format!("SCORE {}", n)` | The same, but gives back a `String` instead of printing |
| `vec![1, 2, 3]` | A `Vec` with these items; `vec![0u32; 64]` is 64 zeros |
| `panic!("could not load {name}")` | Stops the program with this message. On a console it is also shown on the TV ([Crash screens](troubleshooting.md#crash-screens)) |
| `ps2_rt::entry!(main)` | In every game: says which function the game starts in, on each platform |
| `#[derive(...)]` | See [Traits and derive](#traits-and-derive) |

In `println!` and `format!`, `{}` is replaced by the next value, `{name}` by the
variable `name`, and `{:?}` prints anything that derives `Debug`. After a `:` comes how
to print: `{:.2}` is a float with two decimals (3.14159 becomes `3.14`), and `{:04}` a
number filled with zeros to four places (120 becomes `0120`, as in the score of `bricks`
above).

## `use` and modules

A crate's things are in *modules*, named with `::` like folders with `/`:
`bevy_input::gamepad::Gamepad` is the type `Gamepad`, in the module `gamepad`, of the
crate `bevy_input`. `use` brings a name into your file so you can write it short. The
top of a game is a list of them:

From `examples/quads/src/lib.rs`, lines 6-14:

```rust
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_input::gamepad::{Gamepad, GamepadButton};
use bevy_math::{Vec2, Vec3};
use bevy_ps2::{ClearColor, Color, Display, FrameStats, Ps2Plugin, Quad};
use bevy_time::Time;
use bevy_transform::components::Transform;
use ps2_gs::readback::Snapshot;
use ps2_rt::{println, test::Checks};
```

Braces bring in several names of one module at once. `*` brings in all of them:
`prelude` modules are collections of the most common names of a crate, so
`use bevy_ecs::prelude::*;` gives you `Query`, `Res`, `Commands`, `Component` and the
like in one line. With these lines, the game can write `Vec2::new(32.0, 16.0)` instead
of `bevy_math::Vec2::new(32.0, 16.0)`. A name used once may as well be written in full:
`quads` writes `ps2_rt::entry!(main);` without a `use`.

`Vec2::new` is a function that belongs to the type `Vec2` and needs no value to start
from; it is called with `::`, where a method is called with a dot.

## `no_std`: why, and what it changes

Every game here starts with the first of these lines, and most with all three:

From `examples/bricks/src/lib.rs`, lines 26-28:

```rust
#![no_std]
extern crate alloc;
use alloc::format;
```

Rust's **standard library** (`std`) assumes an operating system: files in folders,
threads, a clock, a terminal. A PS2 has none of that; only a small kernel. So games
and the engine are written for **`core`** (the part of Rust that needs nothing: numbers,
`Option`, `match`, slices) plus **`alloc`** (the part that needs only a heap: `Vec`,
`String`, `Box`, `format!`). `#![no_std]` says "this crate does not use `std`",
`extern crate alloc;` says "but it does use `alloc`", and the `use` line brings in the
one thing of `alloc` that `bricks` needs. A game that makes no list and no text, such as
`quads`, has the first line alone.

What it changes for a game: almost nothing, because Bevy and the engine provide what
`std` would.

| You want | With `std` you would use | Here |
|---|---|---|
| A list, text, a box | `Vec`, `String`, `Box` | The same, from `alloc`: `use alloc::{format, string::String, vec, vec::Vec};` |
| To print | `std::println!` | `use ps2_rt::println;` |
| Time | `std::time::Instant` | Bevy's `Res<Time>`: `time.delta_secs()` ([Time](time.md)) |
| A file | `std::fs::read` | Scenes, pictures and sounds through the engine; `ps2_rt::fs::asset(...)` for your own files ([Assets](assets.md)) |
| `sin`, `cos`, `sqrt` | `x.sin()` | `ps2_rt::float::{sin, cos, sqrt, atan2}`, or Bevy's `Vec2` and `Vec3` methods (`.length()`, `.normalize()`) |
| A map from keys to values | `std::collections::HashMap` | `alloc::collections::BTreeMap`, or a `Vec` when there are few |
| Threads | `std::thread` | None: the PS2 has one main core, and systems run one after another ([what of Bevy runs on the console](bevy-in-brief.md#what-of-bevy-runs-on-the-console)) |
| A random number | a crate such as `rand` | The engine's `ResMut<Rng>`, the same on every platform ([Time](time.md)) |

The fifth row in a real game, the square that drifts about behind the menu of `menu`:

From `examples/menu/src/lib.rs`, lines 365-366:

```rust
at.translation.x = 200.0 * ps2_rt::float::sin(drift.seconds * 0.9);
at.translation.y = 90.0 * ps2_rt::float::sin(drift.seconds * 1.8);
```

Where a PC program writes `(drift.seconds * 0.9).sin()`, a game here calls the
runtime's `sin` as a function. Methods that need no library, such as `.abs()`, `.min()`,
`.max()` and `.clamp()`, work as everywhere.

And three things to know:

- **A panic ends the game.** There is no unwinding: the message goes to the log and, on a
  console, to the TV. Check for missing files with `match` or `let ... else` and say
  what was missing, as `hopper` does [above](#option-something-or-nothing).
- **Use `f32`.** `f64` compiles, and is slow on a PS2.
- **Pointers are 4 bytes on a PS2 and in a browser, 8 on a PC.** You do not see that in
  your code; it is why the same data takes a little more memory on a PC
  ([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).

The whole smallest program shows all of it:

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

No `std`; the runtime's `println!` brought in by a `use`; a macro that names the
function to start in; a function. `ps2_rt::test::finish(0)` ends the program and says
"all checks passed": that is the line the test tools wait for
([Testing a game](testing.md)). [The tour of `hello`](first-programs.md#the-hello-example)
goes through it line by line, and tells you what to change to see each line matter.

## When the compiler says no

Rust's compiler refuses more than most, and says why at length. Read the **first**
message (later ones often follow from it), the line it points at, and the lines
starting with `help:`, which often hold the cure word for word. These are the messages
a beginner meets most, each as the compiler of this repository prints it for the small
mistake named:

| The message begins | What you did | What to do |
|---|---|---|
| ``cannot assign twice to immutable variable `score` `` | Changed a variable made without `mut` | `let mut score = 0;` |
| ``mismatched types``, with ``expected `u32`, found `()` `` | Put a `;` after the last line of a function that gives a value back | Take the `;` away (the message says: "remove this semicolon to return this value"). The same message with two other types means just that: one type was wanted, another given |
| ``cannot multiply `u32` by `{float}` `` | Mixed a whole number and a float | Convert one: `coins as f32 * 16.0` |
| ``cannot multiply `Option<u32>` by `{integer}` `` | Used an `Option` as if the value were surely there | Look inside first: `match`, `if let` or `let ... else` |
| ``borrow of moved value: `a` `` | Used a `Vec` or `String` after `let b = a;`, or after giving it to a function | Lend it instead (`&a`), or copy it (`a.clone()`) |
| ``cannot borrow `*scores` as mutable because it is also borrowed as immutable`` | Changed a list while walking through it | Walk through it first and collect what to change; change it afterwards |
| ``non-exhaustive patterns: `&State::Paused` not covered`` | Added a choice to an enum; a `match` does not handle it | Add a line for it, or `_ => {}` for "nothing in every other case" |
| ``cannot find macro `println` in this scope`` | Printed in a `no_std` crate | `use ps2_rt::println;` at the top of the file |
| ``cannot find macro `format` in this scope`` (or `vec`) | Used a macro of `alloc` | `use alloc::format;` (the message offers it), or `use alloc::vec;` |
| ``cannot find type `Vec` in this scope`` (or `String`) | Used a type of `alloc` | `use alloc::vec::Vec;`, or `use alloc::string::String;` |
| ``cannot find module or crate `alloc` in this scope`` | Wrote `use alloc::...` without the line before it | `extern crate alloc;` under `#![no_std]` (the message says so) |
| ``cannot find module or crate `std` in this scope`` | Used `std::...` | There is no `std` here: see the table [above](#no_std-why-and-what-it-changes) for what takes its place |
| ``no method named `sin` found for type `f32` in the current scope`` | Wrote `x.sin()`, `x.sqrt()` or the like | `ps2_rt::float::sin(x)` |

A line `error[E0384]` carries a number: `rustc --explain E0384` prints a page about
that kind of mistake. What goes wrong *after* the compiler is content (installing,
building for the console, a crash while the game runs) is in
[If something goes wrong](getting-started.md#if-something-goes-wrong) and
[Troubleshooting](troubleshooting.md).

## Where you will meet this in the examples

Each idea of this page, and one place where an example uses it. Open the file at that
line, and you can read what stands around it.

| Idea | Where | What it is there |
|---|---|---|
| A crate and its dependencies | `examples/quads/Cargo.toml`, line 10 | The list of crates the game uses |
| A function | `examples/quads/src/lib.rs`, line 105 | `bounce`, a system: called by Bevy every frame |
| `let` and `let mut` | `examples/quads/src/lib.rs`, line 137 | `let mut direction`: changed on the lines below it |
| A constant | `examples/quads/src/lib.rs`, line 18 | `BOUNCERS`, how many squares there are |
| `as` between number types | `examples/quads/src/lib.rs`, line 52 | The screen's width in pixels, made a float |
| A struct with named fields | `examples/rally/src/lib.rs`, line 54 | `Race`, the state of the race |
| A struct that wraps one value | `examples/quads/src/lib.rs`, line 30 | `Velocity(Vec2)` |
| `impl`, `&self`, `&mut self` | `examples/rally/src/lib.rs`, line 63; `examples/bumps/src/lib.rs`, line 89 | Methods that look; a method that changes |
| An enum | `examples/bricks/src/lib.rs`, line 89 | `Phase`: serve, play, lost or cleared |
| `match` | `examples/bricks/src/lib.rs`, line 388 | Which text each of the three lines shows |
| `if` as a value | `examples/quads/src/lib.rs`, line 169 | 50 or 60 pictures a second, from the screen's height |
| `Option` | `examples/rally/src/lib.rs`, line 60 | The player's place, `None` until they finish |
| `if let` | `examples/menu/src/lib.rs`, line 371 | Rewrites the clock's text if there is a clock |
| `let ... else` | `examples/bricks/src/lib.rs`, line 253 | No controller: nothing to do |
| `Result` and `panic!` | `examples/hopper/src/lib.rs`, line 147 | A level that could not be loaded stops the game with its name |
| `&` and `&mut` | `examples/quads/src/lib.rs`, line 105 | What the system reads and what it changes |
| `Vec`, `.push()` | `examples/menu/src/lib.rs`, lines 107 and 180 | The list of every screen opened so far |
| `.clone()` and a move | `examples/bumps/src/lib.rs`, lines 90 and 94 | The triangles copied, then given away |
| `format!` | `examples/bricks/src/lib.rs`, line 389 | `SCORE 0120` |
| `#[derive(...)]` | `examples/menu/src/lib.rs`, line 60 | The eight traits of a screen |
| A closure | `examples/quads/src/lib.rs`, line 59 | `next`, the game's own random numbers |
| `use` | `examples/quads/src/lib.rs`, line 6 | The names the game writes short |
| `#![no_std]` alone | `examples/hello/src/lib.rs`, line 2 | A program that needs no list and no text |
| `extern crate alloc;` | `examples/bricks/src/lib.rs`, line 18 | For `format!` |
| `ps2_rt::float` | `examples/menu/src/lib.rs`, line 365 | `sin` without `std` |
| `ps2_rt::entry!` | `examples/hello/src/lib.rs`, line 5 | Where the program starts |

## Where to go next

- [Bevy in brief](bevy-in-brief.md): how a game is put together from entities,
  components and systems, with one tiny game to type in.
- [Your first two programs](first-programs.md): `hello` and `quads` read from top to
  bottom, with things to change in each.
- [Your first game](first-game.md): the starter that `./x new` makes, turned into a
  small game.
- [The Rust Programming Language](https://doc.rust-lang.org/book/), when you want all
  of Rust: its chapter 4 is the long form of
  [references and borrowing](#references-and-borrowing).
