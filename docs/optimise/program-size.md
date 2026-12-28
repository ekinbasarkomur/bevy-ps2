# Program size

Part of [Optimising for the console](README.md). A console program may take at most
4 MiB of the PS2's 32 MiB, and every megabyte of code is one a level cannot use. The
whole story of how this engine's programs were made smaller, with every measurement, is
[Program size](../inside/program-size.md) in "How Bevy runs on a PS2"; the compiler's
settings for size are in [Build settings for the console](../build-settings.md). This
page places the catalog's three techniques and links there rather than repeating them.

**Status:** making the program smaller and keeping unused features out are in the engine
and run on a console; program chaining and code overlays are not built.

**Where the numbers come from.** Sizes are as `tools/elf-size.py` prints them for a
console build (on a Mac or on CI, as marked); times are *(console)* measurements from
[Build settings](../build-settings.md#what-each-costs-measured-on-a-console). "Used in"
names only games whose source was read (on 2026-12-19); see [Sources](README.md#sources).

## Making the program smaller

In order: see what the program is made of, turn off what is not used, take out Bevy's
reflection, cut down copies of generic code, shorten panic text; and, as a last step,
ask the compiler for size.

- **Runs on:** the build.
- **For:** the program near its 4 MiB budget, or its memory wanted for levels.
- **Our status:** **built, run on a console.** The program by crate:
  `tools/size-by-crate.py` ([Looking at a program's size yourself](../inside/program-size.md#9-looking-at-a-programs-size-yourself)).
  Four parts of Bevy left out, reflection among them (`patches/bevy_input`): `rally`
  2,823 → 2,111 KiB and its frame 7.15 → 6.96 ms *(console)*; `quads` 2,350 →
  1,633 KiB (changelog 0.11.0, Changed). Five build settings, from `default` to
  `size-one-unit` (−42 % for +9 % frame time in `rally`, *(console)*). Counters: the size
  at every build (`elf-size`), and a size guard in CI for `hello`, `quads` and `rally`
  (`tools/size-guard.txt`).
- **Used in:** no sourced example.

**The steps, and what each gave here.**

| Step | In this engine |
|---|---|
| 1. A map of the program by crate | `python3 tools/size-by-crate.py target/ps2/release/<game>.elf`; with two programs, the difference by crate and the 30 symbols that changed most ([Performance](../performance.md#what-a-game-pays-for-what-it-does-not-use)) |
| 2. Turn off unused features of dependencies | Bevy's crates are used without default features (`crates/bevy_ps2/Cargo.toml`) |
| 3. Take out reflection | Off by default, about 430 KiB (a console program, measured on a Mac); a `reflect` feature turns it on ([4.1](../inside/program-size.md#41-reflection-off)) |
| 4. Fewer copies of generic code | The engine's features register their systems only on first use, so a game carries the generic code of the systems it uses ([unused code](#why-an-unused-features-code-stays)) |
| 5. One body for all types | Bevy's insertions, queries and registrations are compiled once and not once a type (`patches/bevy_ecs`): `rally` 1,958 → 1,434 KiB, a whole game 3,497 → 2,387 ([section 8](../inside/program-size.md#8-bevys-generic-code-compiled-once)) |
| 6. Shorter panic text | No builder's paths in a program ([section 3](../inside/program-size.md#no-builders-paths-in-a-program)) |
| 7. Optimise for size | Opt-in: `./x ps2 <game> --release --opt=size-one-unit` ([Build settings](../build-settings.md)) |

**How the repository differs.** The catalog recommends size optimisation for the whole
release build, with only the hot crates at full speed. The engine keeps `opt-level = 2`
as the default and offers the size settings as a choice, because on a console optimising
for size made `rally`'s frame 19 % slower (8.16 against 6.88 ms) and the catalog's
estimate of the cost (about 0.25 % of a frame, from the R5900 interpreter on a small
benchmark) was far too low. The catalog's sizes are also out of date: `quads` is
1,677,117 bytes (1,638 KiB) and `rally` 2,165,701 bytes (2,115 KiB) on CI today
(`tools/size-guard.txt`); in `size-one-unit`, `quads` is about 1,000 KiB (Mac build) and
`rally` 1,229 KiB *(console)*.

## How to keep a game small

What grows a program is the **number of different** systems, queries and bundles. Numbers,
objects in a level and rows of a table cost next to nothing. What each costs today, in KiB on
the console: a small system 4; with `Commands`, a second query and an insert 7; a new kind of
enemy with its thinking and an attack 16.

**A difference in numbers is a field, not a system.** The beetle of `thicket` takes all that
differs between two beetles from Blender:

From `examples/thicket/src/kinds/beetle.rs`:

```rust
        Beetle {
            sight: fields.number("Sight"),
            bite_every: fields.number("BiteEvery"),
            wait: 0.0,
            jaws,
        }
```

and one system moves them all:

From `examples/thicket/src/kinds/beetle.rs`:

```rust
    fn systems(app: &mut App) {
        app.add_systems(Update, hunt);
    }
```

- Change `Sight` on one object → that beetle comes from farther, and the program is the same
  size.
- Write a second kind `FastBeetle` with a `hunt` of its own → both are in the program.

**One `insert` with everything, not five.** `setup` of the beetle inserts its eight components as
one tuple. Every *different* tuple is a bundle of its own with code to register it, so use the
same tuple in two places rather than two that differ by one component.

**A generic function of your own: a thin shell.** `fn react<T: Component>(...)` with forty lines
is forty lines for every `T`. Keep the lines that need `T` in it, and call a second function
without `<T>` for the rest. The engine's `jobs::enlist` is such a shell
([the code](../inside/program-size.md#8-bevys-generic-code-compiled-once)).

**Code that runs once can be small.** `#[optimize(size)]` on a function makes that function
smaller and slower. Good for what runs at the start or once a level; not for what runs each
frame. Expect little: on all of one game's plugins it gave 9 KiB of 2,389.

**Leave the self-test out of what you ship.** In one game it was 158 KiB.

**Measure, before and after:**

```sh
./x ps2 mygame --release
python3 tools/size-by-crate.py before.elf target/ps2/release/mygame.elf
```

The second line lists what grew, by crate and by function. If the program is still too large,
there is another [build setting](../build-settings.md).

## Why an unused feature's code stays

In Bevy, registering a system names its code, so the linker keeps it even if the game
never uses the feature; the cure is to register a feature's work only when a game first
uses it.

- **Runs on:** the build (the linker) and main CPU (registering on first use).
- **For:** a game that draws four rectangles carrying scene loading, collision and sound.
- **Our status:** **built, run on a console.** Features are *jobs*
  (`crates/bevy_ps2/src/jobs.rs`); the program-size experiments started from `develop`
  with the jobs (`rally` 2,823 KiB), and that program ran on a console with all its
  checks ([section 2](../inside/program-size.md#2-the-fix-features-become-jobs)). What
  the jobs save in frame time is not measured. Counter: the size guard for `hello`,
  `quads` and `rally` fails CI if a program grows past its margin
  ([A size guard in CI](../inside/program-size.md#a-size-guard-in-ci)).
- **Used in:** no sourced example.

**Why it happens.** An ordinary library's unused function is dropped by the linker. A
Bevy system added with `add_systems` is named by the program the moment it is added, so
the linker cannot drop it. If the engine's main plugin adds a feature's systems
unconditionally, every game carries that feature. And each system and query is generic,
so each brings its own copy of code.

**What it cost before the fix.** Twenty features registered up front made the code of
`quads` grow from 2,063,628 to 2,660,020 bytes, and `quads` uses none of them; `quads`
went from 2,316 to 2,922 KiB, and the showcase game `gleamway` passed the 4 MiB limit by
228 KiB. The web build hid most of it, which is why it was noticed late: **measure size
on the target's own build.**
[Section 1](../inside/program-size.md#1-the-problem-every-game-carried-every-feature)
tells it in full.

**Three ways to prevent it:**

- *Registering on first use:* the feature's work is added when the game first adds one
  of its components or resources (the engine's jobs).
- *A separate plugin* a game adds with `add_plugins`.
- *A cargo feature:* the code is never compiled in (`debug`, `frame-log`, `reflect`).

Every new engine feature, physics included, follows the rule: nothing is added to the
main plugin unconditionally.

**How the repository differs.** Only in status: the catalog describes the fix as in
progress on a branch; it is merged.

## Program chaining and code overlays

Split the game into separate programs that load each other, or keep a slot in memory
where code for the current level is swapped in.

- **Runs on:** main CPU.
- **For:** the steps above were not enough; the code does not fit in 4 MiB.
- **Our status:** **not built** (searched `LoadExecPS2`, `ExecPS2` and "code overlay":
  none). Counter: the size at every build.
- **Used in:** Ratchet & Clank keeps most of its code in overlays inside the level
  files: "The majority of the game's code is stored in the non-core sections …
  overwritten when a level is loaded"
  ([Wrench docs](https://github.com/chaoticgd/wrench/blob/master/docs/file_loading.md)).

**How it works.**

- *Program chaining.* The game is several programs: menu, racing part, walking part.
  When one ends, it loads the next and jumps to it. Each has its own 4 MiB. Shared state
  (the save, the settings) is left at a fixed place in memory or on the memory card. The
  change is a loading screen.
- *Code overlay.* The main program stays; beside it, at a fixed address, a piece of code
  is loaded, and replaced by another when the level changes.

**With Rust and Bevy.** An overlay needs its code linked at a fixed address and all calls
between it and the main program made through a table. Rust's generic code gets copied to
both sides, and Bevy's registrations of systems and components keep code addresses that
go wrong when the overlay changes. Chaining is much easier, since each program is whole
on its own. The catalog's order: the map and features first; chaining if needed; an
overlay only as the last resort.
