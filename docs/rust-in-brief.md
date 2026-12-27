# Rust in brief, for game makers

Games here are written in **Rust**. This page teaches only the Rust you need to read the
examples and write a game with this engine, with examples shaped like the engine's own.
It is not a full course: [The Rust Programming Language](https://doc.rust-lang.org/book/)
(free, online) is the place for that, when you want more.

**At the end of this page you will know** what a crate and Cargo are; how to write
functions, variables, structs and enums; what `match`, `Option`, references and
borrowing are; what `#[derive(...)]` and `println!` mean; and what `#![no_std]` at the
top of every game is, and what it changes for you (very little).

If you have written a little of any language (Python, JavaScript, C#, Lua), you have
all you need.

On this page: [crates and Cargo](#crates-and-cargo) · [functions](#functions) ·
[variables](#variables-let-and-mut) · [numbers](#numbers-and-their-types) ·
[structs](#structs-your-own-types) · [enums and match](#enums-and-match) ·
[`Option`](#option-something-or-nothing) ·
[references and borrowing](#references-and-borrowing) ·
[lists and text](#lists-and-text-vec-and-string) ·
[traits and derive](#traits-and-derive) · [macros](#macros-you-will-meet) ·
[`use` and modules](#use-and-modules) · [`no_std`](#no_std-why-and-what-it-changes).

## Crates and Cargo

A **crate** is a Rust package: a library, or a program, with its own name. Bevy is a
group of crates (`bevy_ecs`, `bevy_app`, ...); this engine is a few more (`bevy_ps2`,
`ps2-rt`, ...); **your game is a crate too**.

**Cargo** is Rust's build tool. It reads a crate's `Cargo.toml`, fetches the crates it
needs from [crates.io](https://crates.io) (Rust's public package library), and
compiles everything. This is `examples/quads/Cargo.toml`, a whole game's list of
ingredients:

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

`[dependencies]` lists the crates the game uses. `.workspace = true` means "the
version the whole repository agrees on". `default-features = false` switches off the
parts of Bevy that need a full operating system.

You rarely call Cargo yourself here: `./x pc quads` runs it with the right settings for
each platform ([Getting started](getting-started.md)). A game's code is in its `src/`
folder: `lib.rs` is the game, and `main.rs` is three lines that start it on a PC.

## Functions

```rust
fn double(x: u32) -> u32 {
    x * 2
}
```

`fn` starts a function; `x: u32` is a parameter and its type; `-> u32` is the type it
gives back. The last line, written **without a semicolon**, is the value given back.
`return x * 2;` would do the same.

A function that gives nothing back has no `->`:

```rust
fn greet(name: &str) {
    println!("hello, {name}");
}
```

In this engine most of your functions are Bevy *systems*: functions that Bevy calls
every frame ([Bevy in brief](bevy-in-brief.md)).

## Variables: `let` and `mut`

```rust
let lives = 3; // cannot change
let mut score = 0; // can change: "mut" for mutable
score += 10;
let speed: f32 = 4.0; // the type written out
```

Variables cannot change unless you say `mut`. It sounds strict, and it is useful: when
you read `let lives = 3;`, you know `lives` is 3 everywhere below.

Rust works out most types by itself (`3` is a whole number, `4.0` a float), and you
write them only where it cannot tell, or where you want to be clear.

## Numbers and their types

| Type | Holds | Used for, in a game |
|---|---|---|
| `u8` | 0 to 255 | A colour's red, green or blue: `Color(255, 200, 40)` |
| `u32` | 0 to about 4 billion | Counts, scores, frame numbers |
| `i32` | about −2 billion to 2 billion | Whole numbers that can be negative |
| `usize` | an index or a length | `list.len()`, `list[i]`. 4 bytes on a PS2, 8 on a PC |
| `f32` | a float of 4 bytes | Positions, speeds, angles, time |
| `f64` | a float of 8 bytes | **Avoid**: the PS2 has no hardware for it ([why](ps2-explained.md#the-fpu-floats-but-not-quite-like-a-pcs)) |
| `bool` | `true` or `false` | "is this button held?" |

Rust never mixes number types silently. To multiply a count by a float, convert it with
`as`:

```rust
let coins: u32 = 7;
let width = coins as f32 * 16.0; // 112.0
```

In a debug build, a whole number that overflows (a `u8` at 255 plus 1) stops the program
with a message instead of wrapping round to 0. That catches mistakes early.

## Structs: your own types

A **struct** puts several values together under one name:

```rust
struct Enemy {
    name: &'static str,
    health: u32,
    speed: f32,
}
```

Make one by giving every field, and read a field with a dot:

```rust
let mut bat = Enemy { name: "bat", health: 10, speed: 2.5 };
bat.health -= 4;
println!("the {} has {} left", bat.name, bat.health);
```

Functions that belong to a type go in an `impl` block. `&self` means "this one,
to look at"; `&mut self` means "this one, to change":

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

and call them with a dot: `bat.hit(4); if bat.is_dead() { ... }`.

A struct can also have unnamed fields, numbered `.0`, `.1`. You will see that often
for a type that just wraps one value:

```rust
struct Score(u32);

let mut score = Score(0);
score.0 += 1;
```

The engine's `Color(255, 200, 40)` is such a struct, with three `u8`s.

## Enums and `match`

An **enum** is a type that is *one of* a fixed list of choices. Each choice can carry
its own data:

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

`{ .. }` means "whatever the fields are". Add a fourth choice to `State` later, and every
`match` that does not handle it becomes an error: the compiler shows you each place to
change.

## `Option`: something, or nothing

Rust has no `null`. A value that may be missing is an `Option`: either `Some(value)` or
`None`. You have to look before you use it:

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

The second one, `let ... else`, is how a Bevy system says "if there is no controller,
there is nothing to do": `let Some(gamepad) = gamepads.iter().next() else { return };`.

**`Result`** is the same idea for things that can fail: `Ok(value)` or `Err(error)`.
Loading a file gives one, because the file may be missing:
`scenes.load("characters/CH_Walker.scn", ...)` is `Ok(id)` or `Err(why)`.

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

The `&` in front of a type means "a borrowed look at", `&mut` "a borrowed hand on". The
compiler checks the rule above at every line. If one part of the code could change a
list while another part is walking through it, the program does not compile, so that
kind of bug never reaches a console.

Bevy uses the same rule to know which systems may run at the same time: a system that
asks for `&Transform` only reads, one that asks for `&mut Transform` writes.

Two things follow from ownership that you will notice:

- `let b = a;` *moves* a `Vec` or a `String` from `a` to `b`; `a` cannot be used after
  that. Small plain values (numbers, `bool`, and types marked `Copy`) are copied
  instead.
- A value is freed when its owner goes away. There is no garbage collector, and nothing
  to free by hand.

## Lists and text: `Vec` and `String`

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

`for x in &list` walks through a list; `for i in 0..5` counts 0, 1, 2, 3, 4.

Both `Vec` and `String` take memory from the heap each time they grow. In code that runs
every frame, avoid making new ones without need
([Performance](performance.md#game-code)).

## Traits and derive

A **trait** is a list of abilities a type can have: `Clone` (can be copied with
`.clone()`), `Debug` (can be printed with `{:?}`), `PartialEq` (can be compared with
`==`), or Bevy's `Component` (can be part of an entity).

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

In this engine you will mostly write `#[derive(Component)]` and
`#[derive(Resource)]`, which make a struct usable by Bevy.

## Macros you will meet

A name with a `!` is a **macro**: code that writes code when the program is compiled.
You use them like functions:

| Macro | What it does |
|---|---|
| `println!("x = {}", x)` | Prints a line. On a console it goes to the development link's log; on a PC to the terminal; in a browser beside the picture |
| `format!("SCORE {}", n)` | The same, but gives back a `String` instead of printing |
| `vec![1, 2, 3]` | A `Vec` with these items |
| `panic!("could not load {name}")` | Stops the program with this message. On a console it is shown on the TV |
| `ps2_rt::entry!(main)` | In every game: says which function the game starts in, on each platform |
| `#[derive(...)]` | See [Traits and derive](#traits-and-derive) |

In `println!` and `format!`, `{}` is replaced by the next value, `{name}` by the
variable `name`, `{:?}` prints anything that derives `Debug`, and `{:.2}` prints a float
with two decimals.

## `use` and modules

A crate's things are in *modules*, named with `::` like folders with `/`. `use` brings a
name into your file so you can write it short:

```rust
use bevy_math::Vec2;
use bevy_ps2::{Color, Quad};

let quad = Quad { size: Vec2::splat(40.0), color: Color(255, 200, 40) };
```

`prelude` modules are collections of the most common names of a crate:
`use bevy_ecs::prelude::*;` brings in `Query`, `Res`, `Commands`, `Component` and the
like, all at once.

## `no_std`: why, and what it changes

Every game here starts with the first of these two lines, and nearly every one with both:

```rust
#![no_std]
extern crate alloc;
```

Rust's **standard library** (`std`) assumes an operating system: files in folders,
threads, a clock, a terminal. A PS2 has none of that; only a small kernel. So games
and the engine are written for **`core`** (the part of Rust that needs nothing: numbers,
`Option`, `match`, slices) plus **`alloc`** (the part that needs only a heap: `Vec`,
`String`, `Box`, `format!`). `#![no_std]` says "this crate does not use `std`", and
`extern crate alloc;` says "but it does use `alloc`".

What it changes for a game: almost nothing, because Bevy and the engine provide what
`std` would.

| You want | With `std` you would use | Here |
|---|---|---|
| A list, text, a box | `Vec`, `String`, `Box` | The same, from `alloc`: `use alloc::{vec::Vec, string::String, format};` |
| To print | `std::println!` | `use ps2_rt::println;` |
| Time | `std::time::Instant` | Bevy's `Res<Time>`: `time.delta_secs()` |
| A file | `std::fs::read` | Scenes, pictures and sounds through the engine; `ps2_rt::fs::asset(...)` for your own files ([Assets](assets.md)) |
| `sin`, `cos`, `sqrt` | `x.sin()` | `ps2_rt::float::{sin, cos, sqrt, atan2}`, or Bevy's `Vec2` and `Vec3` methods (`.length()`, `.normalize()`) |
| A map from keys to values | `std::collections::HashMap` | `alloc::collections::BTreeMap`, or a `Vec` when there are few |
| Threads | `std::thread` | None: the PS2 has one main core, and Bevy runs systems one after another |
| A random number | a crate such as `rand` | The engine's `Res<Rng>`, the same on every platform ([Time](time.md)) |

And three things to know:

- **A panic ends the game.** There is no unwinding: the message goes to the log and, on a
  console, to the TV. Check for missing files with `match` or `let ... else` and say
  what was missing.
- **Use `f32`.** `f64` compiles, and is slow on a PS2.
- **Pointers are 4 bytes on a PS2 and in a browser, 8 on a PC.** You do not see that in
  your code; it is why the same data takes a little more memory on a PC
  ([Three platforms](PLATFORMS.md#what-is-not-the-same-and-cannot-be-promised)).

The whole smallest program, `examples/hello/src/lib.rs`, shows all of it:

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

`ps2_rt::test::finish(0)` ends the program and says "all checks passed": that is the
line the test tools wait for ([Testing a game](testing.md)).

## Where to go next

- [Bevy in brief](bevy-in-brief.md): how a game is put together from entities,
  components and systems, with one tiny game.
- [Getting started](getting-started.md): install Rust and the tools, and run an example.
- When the compiler says no: its messages are long because they are helpful; read the
  first one, and the lines starting with `help:`.
