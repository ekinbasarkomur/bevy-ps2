# 5. Program size

Part of [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md). Previous chapter:
[One game, three platforms](three-platforms.md).

This chapter of the story is about a limit
only the console has: **a program may take at most 4 MiB** of the PS2's 32 MiB
([the budget](../bevy-on-ps2.md#the-machine-in-one-page)). On a PC nobody counts the
megabytes of a game's code. On a PS2, every one of them is a megabyte the game cannot
use for its levels, and at 4 MiB the build stops.

**Where things stand.** Everything this chapter describes is merged on `develop` and
is part of 0.11.0 (see the [changelog](../../CHANGELOG.md)), but for [section 8](#8-bevys-generic-code-compiled-once),
which came with 0.13 and made programs a quarter to a third smaller again. [Section 4](#4-the-experiments)
tells how it was found: each idea was first tried on a branch of its own, from the same
starting point, and measured on a console ([section 5](#what-the-console-measured)). The
four Bevy-side changes were then merged together: programs a quarter smaller and a frame
slightly faster. Optimising for size was merged as a choice, not the default: five
[build settings](../build-settings.md), because optimising everything for size makes a
frame up to a fifth slower.

Every size on this page was measured with the console's real toolchain and link, **on a Mac**
unless it says CI, as `tools/elf-size.py` prints it ("program uses N KiB of RAM"). The
programs of today pass on a console; the experiments on this page have not run there, unless
it says so. In every experiment the pictures' checksums on PC and web came out unchanged.

## A few words first

- **Code** (the `.text` part of a program) is the machine instructions. The rest is
  fixed data: text, tables, the initial values of statics.
- **The linker keeps a function only if something it keeps names it**, starting from
  `main`. A function nothing calls is dropped. That is the whole lever of this chapter:
  to leave code out, make sure nothing that is always kept names it.
- **A generic function** (`fn largest<T>(list: &[T])`) is compiled once **for every
  type it is used with**: `largest::<u8>`, `largest::<f32>` and `largest::<Vec3>` are
  three separate copies in the program. Bevy's ECS is generic almost everywhere: every system and
  every query has its own copies of the code that prepares and runs it.
- **LTO**, link-time optimisation: in a release build the compiler looks at the whole
  program at once, game, Bevy and engine, and can remove and merge across crates.

## 1. The problem: every game carried every feature

**What went wrong.** Between 0.10.1 and 0.11.0 the engine gained some twenty features:
tweens, cameras, collision, levels, menus, particles, fog, debug drawing and more. Each
did what a Bevy plugin usually does: it added its systems in `Ps2Plugin::build`, and the
renderer's drawing system asked for its components in its queries.

But `Ps2Plugin::build` and the drawing system are in every game. Whatever they name is
therefore kept in every game, used or not. A game that never makes a tween still had
the tween system, its queries and all their generic copies.

**What was found.** The console builds grew, all of them, by about 600 KiB:

| Program | v0.10.1 | With every feature registered up front |
|---|---|---|
| `quads` (the smallest game with the plugin) | 2316 KiB | 2922 KiB |
| `rally` (a 3D game with a level from Blender) | 2647 KiB | 3099 KiB |
| `menu` | 2666 KiB | 3563 KiB |
| `gleamway` (the showcase game, new) | | **4324 KiB: over the 4096 KiB budget** |

(From [`console-todo/program-size.md`](../../console-todo/program-size.md): the middle
column is from CI's builds.)

**How the cause was found.** The linker can write a *map*: a list of every function it
kept and its size. The maps of `quads` before and after showed the code alone growing
from 2,063,628 to 2,660,020 bytes, and the new bytes were the features' systems and
their queries. `quads` uses none of those features. A Bevy system with its queries is
5 to 30 KB of program ([Performance](../performance.md#what-a-game-pays-for-what-it-does-not-use));
measured on the web build, the eight queries of tweens, delays and cooldowns alone
added 118 KB to a game without any.

## 2. The fix: features become jobs

**What was done** (commit "a game has code only for what it uses", merged on
`develop`). The plugin now registers only what every game needs: reading the
controllers, drawing, sound, rumble. Every other feature's per-frame work is a
**job**: a plain function that is handed the world. A job is put on a list **the first
time the game uses the feature**, and three functions of the plugin run the lists each
frame, in place of about twenty systems
([`crates/bevy_ps2/src/jobs.rs`](../../crates/bevy_ps2/src/jobs.rs)).

"The first time the game uses it" is decided by what the game's own code names, so the
linker sees it the same way:

- **A component's `on_add` hook.** Bevy calls a component's hook when the component is
  first added to an entity. The hook is part of the program only if some code names the
  component. From [`crates/bevy_ps2/src/timers.rs`](../../crates/bevy_ps2/src/timers.rs):

  ```rust
  #[derive(Component, Clone, Debug)]
  #[component(on_add = enlist_delays)]
  pub struct Delay(Timer);

  fn enlist_delays(mut world: DeferredWorld, _: HookContext) {
      jobs::enlist::<Delay>(&mut world, tick_delays);
  }

  /// Moves every [`Delay`] component on by the frame's time.
  fn tick_delays(world: &mut World, state: &mut State, delta: Duration) {
      jobs::each::<&mut Delay>(world, state, |mut delay| {
          if !delay.0.is_finished() || delay.0.just_finished() {
              delay.0.tick(delta);
          }
      });
  }
  ```

  A game that writes `Delay::new(2.0)` somewhere names `Delay`, and with it the hook,
  the job and the query inside it. A game that never does has none of that code.
- **A method a game calls.** `Levels::switch_to`, `Actions::bind` and
  `Scenes::unload_since` leave their job in their resource, and the plugin's runner
  picks it up.

The renderer no longer asks for optional components either: the jobs hand it plain
lists (styled texts, tile maps, shadows, lamps, bent skins) and the functions that draw
them.

The rule that keeps this true, in the module's own words: "Nothing the plugin always
does may name such a component or job: one query for it in a system of the plugin, and
every game has the code again."

**What was found** (measured on a Mac):

| Program | v0.10.1 | Every feature up front | With jobs |
|---|---|---|---|
| `quads` | 2316 KiB | 2922 KiB | **2349 KiB** |
| `rally` | 2647 KiB | 3099 KiB | **2825 KiB** |
| `menu` | 2666 KiB | 3563 KiB | **3009 KiB** |
| `gleamway` | | 4324 KiB | **3709 KiB**, under the budget again |
| `quads`, code only | 2,063,628 bytes | 2,660,020 bytes | 2,080,788 bytes |

What `quads` still carries over 0.10.1, about 17 KB of code, is what cannot be told
from the types a game names: messages and resources a game's own systems may ask for at
any time, a second controller, sound groups, and the list of jobs itself. `rally`'s
growth is its own: its level is read by the scene loader, which now builds colliders,
props and the like from what the file says, and what a file says is not known when the
program is linked.

**Required components could cost a game that has none of them.** A component may
bring others with it (`#[require(ActionState)]` on `PlayerInput`). The function the
derive writes for that is an ordinary, not an `#[inline]`, function, so it is compiled
into the engine whether a game uses the component or not; the linker then drops it,
but while a crate was compiled in several pieces it had by then changed how the rest
was split up and inlined. For `PlayerInput` and `MoveFromAction` (`action_state.rs`)
that made `quads` 13 KB and `rally` 18 KB larger on the web, though neither names
them, and their `impl Component` was written out by hand to avoid it. Since release
builds compile each crate as one piece ([below](#one-piece-a-crate-in-every-release-build)) the derive
costs nothing: both are derived again, and the size guard's six programs came out the
same to the byte. So: run the size guard, and trust it.

**A property rule carried the kinds' code.** The same rule holds inside one feature.
`app.property` (a custom property from Blender becomes a component) and kinds
([the workflow pages](../workflow/README.md)) share one list of rules and the two
observers that act on it. When kinds were merged, a game that had only property rules
grew by 64 to 97 KiB on the console, though it had no kind. Building the same example
on each merge in turn showed which merge it was, and `tools/size-by-crate.py` on the
two programs named the functions that had arrived. There were four causes, and each has
a pattern that removes it:

- **What builds a kind, and what finds the objects a property names, were called
  directly** by the observer that settles a scene. Now the list keeps a function
  pointer for each, set by the first `app.kind` and the first `app.property_object` or
  `app.property_in_scene`. A game that calls neither names neither function, and with
  them go `KindOf` and `UnknownKind`: every type of component a command inserts is
  about 6 KiB of code.
- **The observers asked for queries.** Each set of components a query names is code of
  its own, and one of the three named `ChildOf`. A component that a query names is
  registered, and registering `ChildOf` brings in everything a hierarchy needs (its
  hooks, `Children`): about 20 KiB in `hopper`, which has no hierarchy. The observers
  now take `&World` and read with `world.get::<T>()`, which looks a type up and
  registers nothing.
- **`entity.remove::<T>()` was written in the closure of every rule**, so each rule's
  type had a remove command of its own: 3 KiB a rule. One function now takes the
  component off by its `TypeId`.
- An observer that reads the whole world cannot also write a message, so `Ready` is
  written by a command queued last. The order things happen in is unchanged.

| Console program | Before kinds | With kinds merged | Now |
|---|---|---|---|
| `bumps` (two rules) | 2072 KiB | 2149 KiB | **2114 KiB** |
| `hopper` (two rules) | 2239 KiB | 2329 KiB | **2276 KiB** |
| `gleamway` (two rules) | 3185 KiB | 3249 KiB | **3230 KiB** |
| `doors` (one rule) | | 2647 KiB | **2626 KiB** |
| `workflow` (four kinds) | | 2601 KiB | **2599 KiB** |
| `scene` with one rule added | 2007 KiB | 2103 KiB | **2054 KiB** |
| `scene` with a rule and a kind | | 2103 KiB | **2069 KiB** |

(Measured before occluders and blasts were merged; with them `workflow` is 2605 KiB,
the others the same, and `blast` went from 2589 to 2566.)

What is left over "before kinds", about 40 KiB, is what kinds gave to plain property
rules as well, and it cannot be told from the code whether a game's files use it: a
copy of a prop may set its prop's properties again, which takes a second observer
(for the whole scene, once it is spawned) and the code that sorts a copy's values
from its prop's; and every scene sends `Ready` and gets a `SceneReady`. About 1.5 KiB
is the one rule for switches (`Value::is_on`).

**So the first `app.property` of a game costs about 106 KiB** on the console (`scene`:
1948 KiB without a rule, 2054 KiB with one; it was 58 KiB before kinds), and **the
first kind 15 KiB on top**. A further rule costs little beyond the command that
inserts its component. None of these programs has been run on a console since.

**A job could be in a program twice.** The draw distance's hook is named by two
components (`DrawDistance` and `DrawWithin` both say `on_add = enlist`), and the hook
and the job it enlists were marked `#[inline]` like everything else in the module. A
function marked so is compiled wherever it is used, and here that was two places, so
`draw-distance` and `city` each held the whole job twice: `draw_distance::limit`,
33 KiB, was in the symbol table two times. Without the mark on those two functions
they are compiled once, in the engine, and the linker still drops them from a game
that names neither component: `draw-distance` went from 2336 to 2299 KiB and `city`
from 3045 to 3003, and `hello`, `quads` and `rally` are the same to the byte. (The
occluders' job was cured the same way before it was merged.) So `#[inline]` keeps
small functions out of games that do not call them, and a hook shared by several
components and its job are the exception: look for a name that is listed twice in
`tools/size-by-crate.py`'s symbols.

**What it costs in time.** Three tests a frame of "is anything on this list", three of "has a
method asked for its job", and a call through a pointer where a feature draws. Nothing per
triangle. The three runners replace some twenty systems that each did nothing, so the frame is
expected to be *faster*; that has **not been measured by itself**. An empty `App::update()`
took 264 µs on a console on 27 December 2026, 297 before 0.11.

## 3. Three smaller things

### `small_app()`: an `App` without its list of types

`App::new()` starts Bevy's *type registry* (the list behind *reflection*, Bevy's way of
looking into types while the program runs) and puts every number type and `String` on
it, with the code to read, write and compare each. Nothing in a `no_std` game calls
that code, but once the list is made, it is in the program: about 400 KB.
`bevy_ps2::small_app()` is the same `App` with the list empty
([Reference](../reference.md#small_app)):

```rust
bevy_ps2::small_app().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
```

`gleamway` uses it. (That was the state before [4.1](#41-reflection-off). Since
reflection became a feature that is off by default, `App::new()` makes no such list,
and `small_app()` returns `App::new()`: it saves its 400 KB only in a game built with
the `reflect` feature.)

### A size guard in CI

The 4 MiB check only fails once a program is over it, long after the growth began. So
[`tools/size-guard.py`](../../tools/size-guard.py) keeps the sizes of three programs
and fails CI when one is larger than its figure by more than a small margin:

| Program | What its growth says | Margin |
|---|---|---|
| `hello` | No Bevy: if only this grows, look in the runtime | 2 KiB |
| `quads` | The smallest Bevy game: if this grows and `hello` does not, the plugin or Bevy put something into every game | 6 KiB |
| `rally` | A 3D game: if only this grows, the scene loader or the 3D renderer did | 6 KiB |

The margins are smaller than the smallest thing worth catching: one more system is 8 KB
or more. The figures are recorded from CI's builds
([`tools/size-guard.txt`](../../tools/size-guard.txt)); see
[Testing](../testing.md#the-size-guard).

### No builder's paths in a program

A panic message names the source file it comes from, with its full path, and that path
was the path on the machine that built it: a home folder, and with it a user name, in
every program. `./x` now has the compiler write neutral names instead
(`--remap-path-prefix`, in [`x`](../../x)):

```sh
REMAP=("$HOME=/home"
       "${CARGO_HOME:-$HOME/.cargo}=/cargo"
       "$(rustc --print sysroot)=/rustc"
       "$ENGINE=/bevy-ps2")
```

A side effect the size guard needs: a program is now the same size on every machine.
With this, the three programs below are 2824 KiB (`rally`), 2348 KiB (`quads`) and
3707 KiB (`gleamway`): the starting point of every experiment that follows.

## 4. The experiments

With the jobs in, `quads` was back near its 0.10.1 size. But it was still more than
half of the budget for a game that draws rectangles. Where did 2.3 MiB go? Each idea
below was tried **on a branch of its own, from the same starting point** (`rally` 2824,
`quads` 2348, `gleamway` 3707 KiB), built and measured on its own, so that each number
says what that one change does. On all of them the PC and web checks pass and the
reference checksums are unchanged. All four were merged afterwards, together
(changelog 0.11.0, "Four parts of Bevy left out").

### 4.1 Reflection off

**The problem.** *Reflection* (the `bevy_reflect` crate) lets a program look into its
types while it runs: list a struct's fields by name, read one, write one. Bevy's editor
tools and its scene files use it. Nothing in this engine does. Yet it was on, and
`small_app()` only emptied its list; the machinery itself stayed.

**What was found.** Bevy's input crate, `bevy_input` 0.20.1, needs it on. Its gamepad
code (which the engine needs for the controllers) has one line that uses a reflection
type without the guard every other such line in the file has:

```rust
use bevy_ecs::{
    // ...
    reflect::ReflectMessage,    // exists only when reflection is on
    // ...
};
```

So `features = ["gamepad"]` does not build unless `bevy_reflect` is on as well, and
turning it on in `bevy_input` turns it on in `bevy_app`, `bevy_ecs` and `bevy_math`
too.

**What was tried** (branch `exp/size-reflect`). A copy of `bevy_input` 0.20.1 in
`patches/bevy_input`, with that one import moved behind the same guard as the rest
(its `PATCH.md` has the whole diff):

```rust
#[cfg(feature = "bevy_reflect")]
use bevy_ecs::reflect::ReflectMessage;
```

used in place of the published crate through the top `Cargo.toml`:

```toml
[patch.crates-io]
bevy_input = { path = "patches/bevy_input" }
```

Reflection becomes a feature of `bevy_ps2`, `reflect`, off unless a game asks for it.

**Results so far.** `rally` 2824 → 2397 KiB (**−427**), `quads` 2348 → 1919 KiB
(**−429**). `bevy_reflect` (226 KiB) and `erased_serde` (118 KiB) leave the program,
with `serde` and `typeid`. `gleamway` 3707 → 3695 KiB: it was on `small_app()` already.
Bevy's own repository still had the unguarded import when this was checked
(2026-12-19); the patch is the kind that could go upstream.

### 4.2 Time without Bevy's time plugin

**The problem.** Bevy's `TimePlugin` sets up four clocks, the fixed-step loop, delayed
commands, and one system that only runs when the program exits, to quiet the queue of
delayed commands. A console program never exits in the usual way.

**What was tried** (branch `exp/size-time`). `Ps2Plugin` registers the same resources
and systems itself, minus the exit-time one, with `insert_resource` instead of
`init_resource`.

That last part is a lesson of its own. `init_resource::<T>()` makes the value with
`T::default()` *inside Bevy*, which compiles Bevy's generic code for `T` once more;
`insert_resource(T::default())` makes it in the caller. On `develop` the plugin already
says so in a comment: "`insert_resource` and not `init_resource`, which is 1 KB more of
program for each type". Here it was about 35 KiB of the saving.

**Results so far.** `rally` 2824 → 2749 KiB (**−75**), `quads` 2348 → 2275 KiB (**−73**).

### 4.3 Input without Bevy's input plugin

**The problem.** The plugin hands each controller change to Bevy as a raw event, and
Bevy's `InputPlugin` turns raw events into the `Gamepad` component, with nine kinds of
gamepad message and two systems.

**What was tried** (branch `exp/size-input`). The engine writes each change straight
into the `Gamepad` component itself, as Bevy's system would with the settings the
plugin used, and registers only the two messages a game uses
(`GamepadConnectionEvent` and `GamepadRumbleRequest`).

**Results so far.** `rally` 2824 → 2692 KiB and `quads` 2348 → 2216 KiB (**−132**
each). **What is lost:** `GamepadSettings` (Bevy's dead zones and thresholds) no longer
changes anything; the engine's own `DeadZone` still works.

### 4.4 Leaving out a warning nobody could see

**The problem.** Bevy's transform plugin adds `ValidateParentHasComponentPlugin`: an
*observer* (a function Bevy calls whenever a component is inserted) on every
`GlobalTransform`, with a message and a system, only to print warning B0004 when a
child's parent has no `GlobalTransform`. It prints through the `log` crate, and the
engine installs no logger on any platform. The warning has never been shown.

**What was found.** It was the program's only observer. Removing it removes Bevy's
whole observer machinery from the program, not just the check.

**What was tried** (branch `exp/size-transform-check`). The engine's transform plugin
leaves it out; propagation is unchanged.

**Results so far.** **−96 KiB** in `rally` and in `quads`.

### The four together

| Program | Start | All four |
|---|---|---|
| `rally` | 2824 KiB | **2109 KiB** |
| `quads` | 2348 KiB | **1631 KiB** |
| `gleamway` | 3707 KiB | **3399 KiB** |

The parts overlap a little, so the sum of the four savings is slightly more than the
saving of all four together.

## 5. The compiler's setting: optimise for size

### What `opt-level` does

The compiler can make the same Rust into faster code or smaller code, and the setting
that chooses is `opt-level`. Release builds in this repository use `2`, "fast". `"z"`
means "as small as possible". The differences that matter here:

- **Inlining.** At `2` the compiler copies the body of a small function into each place
  that calls it: no call, no return, and more chances to simplify. A helper called from
  40 places is then in the program 40 times. At `"z"` it mostly stays one function,
  called 40 times.
- **Loop unrolling.** At `2` a loop of four steps may become the body written four times
  in a row, to save the jumps. At `"z"`, not.
- **Generic copies.** Each generic copy (one per type, see above) is inlined into in
  turn, so at `2` the growth multiplies through Bevy's layers of small generic
  functions.

This is why Bevy's ECS shrinks the most. Its scheduling, its queries and its plugin
set-up are generic code, copied for every system and component type, and most of it
runs once at start-up or once a frame, not once per triangle. The repository's own
note on the setting: that code "runs once or seldom, and is about 40 % smaller so".

**The risk.** The code that does run per triangle, per sprite and per vector (packets
for the GS, `Vec3` maths, `memcpy`) also stops being inlined: a one-instruction helper
becomes a call each time. On a 294 MHz CPU that may cost frame time. That was then
measured on a console: [What the console measured](#what-the-console-measured).

### What was tried

Three variants, each from the same starting point (2824 / 2348 / 3707 KiB), and each for
the **console's** release build only: PC and web keep `opt-level = 2`.

| Variant | Branch | `rally` | `quads` | `gleamway` |
|---|---|---|---|---|
| `opt-level = "z"` | `exp/size-opt-z` | 1586 KiB | 1357 KiB | 1956 KiB |
| `"z"` and `codegen-units = 1` | `exp/size-opt-z-cgu1` | 1483 KiB | 1263 KiB | 1816 KiB |
| `"z"`, with the frame's code kept fast | `exp/size-opt-z-hot` | 1626 KiB | 1387 KiB | 1998 KiB |

(`hello`, without Bevy, grows by 4 KiB with `"z"`, from 205 to 210: a small program has
little generic code to save on.)

### What the console measured

**Measured on a PlayStation 2.** The figure is Pebble Rally's work per frame, the mean
of 600 frames (frames 100 to 700 of a race with nobody at the controller). The starting
point was run three times, first, in the middle and last: its mean moved by at most
25 µs (0.35 %) between runs, so a difference of a few tenths of a millisecond is real.
The programs' sizes on the console machine are byte for byte the Mac's.

| Setting | `rally` | `quads` | `gleamway` | Work per frame | Against the start |
|---|---|---|---|---|---|
| Starting point (`opt-level = 2`), three runs | 2823 KiB | 2350 | 3708 | 7.15 / 7.13 / 7.15 ms | |
| The four Bevy-side changes, `opt-level = 2` | 2111 | 1633 | 3400 | 6.96 ms | −2.5 % |
| `opt-level = "z"` | 1585 | 1356 | 1955 | 9.68 ms | +34 % |
| `"z"` and `codegen-units = 1` | 1483 | 1264 | 1816 | 9.57 ms | +34 % |
| `"z"`, the frame's code kept fast | 1626 | 1388 | 1998 | 7.76 ms | +8.6 % |
| the same, with all of `bevy_ps2` kept fast | 2192 | | | 7.48 ms | +4.7 % |
| The four changes and `"z"` with the frame's code kept fast | 1288 | 1049 | 1900 | 7.60 ms | +6.4 % |

Split by the engine's counters, for the first runs: drawing in 3D took 4.34 ms at the
start, 5.89 ms with `"z"`, 4.41 ms with the frame's code kept fast; the game's and
Bevy's systems 2.09 ms at the start and 2.57 ms with the frame's code kept fast; the
CPU's clipping path 0.98, 1.58 and 1.13 ms.

Every run passed rally's 8 checks on the console with the same mean number of
triangles (1043): each draws the same race.

What it says, in plain words:

- **`"z"` everywhere is too slow.** The program is 44 % smaller, but a frame takes a
  third longer, most of it in drawing: the small functions the drawing loop calls for
  every triangle are no longer built into it, and each call costs time. (A smaller
  program fitting the CPU's 16 KB instruction cache better did not make up for it.)
- **`codegen-units = 1` changes nothing that matters for speed**: about 100 KiB
  smaller again, the same frame time as `"z"`.
- **Keeping the frame's code fast gets most of it back**: the program is almost as small
  as with `"z"` (1626 KiB against 1586), and drawing in 3D is within 0.07 ms of the
  starting point. What remains, about 0.6 ms, is in two places still compiled for size:
  Bevy's own per-frame work (scheduling the systems, running queries: +0.48 ms) and the
  CPU's clipping path (+0.15 ms). Compiling the whole of `bevy_ps2` for speed brings it
  to +4.7 %, but the program grows by 566 KiB, most of the saving.
- **The four Bevy-side changes make a frame faster, not slower**: 0.18 ms less (seven
  times what a run varies by itself), with `rally` 25 % smaller. Less of Bevy runs each
  frame (no input plugin's systems, no time plugin's extra system, no observer).
- **Together with the size setting**, `rally` is 1288 KiB, 54 % smaller than at the
  start, and a frame takes 7.60 ms. All of that time is the compiler setting's: 0.64 ms
  more than the four changes alone, for 823 KiB less.
- A frame has 20 ms (50 Hz) or 16.7 ms (60 Hz): every setting leaves room, but the time
  is the game's, and a setting that takes a third of it for nothing is not the right
  default.

**`codegen-units = 1`.** The compiler normally splits each crate into pieces and
compiles them in parallel, which is faster but stops it from seeing the whole crate at
once. With one piece, it finds more to share and drop: about 100 KiB more off `rally`,
for a slower build.

#### One piece a crate, in every release build

Since 0.13 the workspace's `[profile.release]` has `codegen-units = 1` too (the numbers
above were measured before that, with sixteen pieces). The reason was not the size but
the size guard. With sixteen pieces, a new module moves the places where a crate is cut,
and code that has nothing to do with the module is compiled differently: a game that
does not use the module came out up to 10 KB larger or smaller. Measured when the level
flow module was added (bytes; neither game uses it):

| | sixteen pieces, before → after | one piece, before → after |
|---|---|---|
| web `quads` | 1,698,760 → 1,706,598 | 1,619,215 → 1,619,215 |
| web `rally` | 2,209,403 → 2,219,350 | 2,109,226 → 2,109,226 |
| console `quads` | 1,677,373 → 1,676,733 | 1,558,461 → 1,558,461 |
| console `rally` | 2,163,653 → 2,163,653 | 2,004,677 → 2,004,677 |

With one piece the two builds are the same to the byte, so what the guard sees is what a
change really adds, and the `#[inline]` marks some modules carry only to calm the
pieces are no longer needed for that. The programs are 5 to 7 % smaller as well. The
pictures did not change (the reference checksums are the same). **Not measured on a
console:** the frame's time with one piece and `opt-level = 2`; with `"z"` it made no
difference (above).

One thing still moves a game that does not use a new module, by a few bytes: a query
or system parameter of exactly the same type as one the game does use. The draw
distance's job first asked for the cameras with the renderer's own query type
(`Query<(Entity, &Camera3d, &GlobalTransform, Option<&CameraPriority>)>`), for places
with a plain `Query<&GlobalTransform>`, and for the meshes with `Res<Meshes>`. While
the crate is compiled, before anything unused is dropped, the code Bevy makes for such
a type then has two users and is kept as a function of its own instead of being folded
into its one user: `rally`, which has no draw distance, came out 128 bytes larger on
the console and 21 smaller on the web. Measured one at a time (bytes, `rally`):

| The job asks for | console | web |
|---|---|---|
| all three as above | +128 | −21 |
| queries of its own (`With<Camera3d>` as a filter; the place together with a `Has<..>`), still `Res<Meshes>` | +128 | 0 |
| the same, `Option<Res<Meshes>>` | +128 | |
| the same, the meshes through `World::try_resource_scope` | +640 | |
| the same, the meshes through `World::get_resource`, the rest read with `SystemState::get` | 0 | 0 |

So the job reads the world with parameter types nobody else has and takes what it
changes out of the world first (`limit` in `crates/bevy_ps2/src/draw_distance.rs`). To
find such a thing: leave the new module's job out of its `on_add`, then put its
parameters back one at a time, building `rally` each time.

**Size everywhere, speed where the frame goes** (`exp/size-opt-z-hot`). The console
build reads a file of its own (on the branch `tools/ps2-profile.toml`; today
`tools/build-settings/size-fast-frame.toml`, chosen with `--opt=size-fast-frame`), with
`"z"` for everything but the small crates whose code runs every frame:

```toml
[profile.release]
opt-level = "z"

# The graphics chip's packets and the vector unit's batches: every triangle and sprite.
[profile.release.package.ps2-gs]
opt-level = 2

# The heap (every allocation), the float helpers and the clock (read for the frame's
# timings).
[profile.release.package.ps2-rt]
opt-level = 2
```

and the same for `glam` (vector maths), `bevy_transform` and `compiler_builtins`
(`memcpy` and friends). In `bevy_ps2` itself, the functions a frame spends its time
in (22 on the branch, 27 today) (drawing, skinning, collision, transforms, animation) are marked one by one:

```rust
#[optimize(speed)]
fn meets(triangle: &[Vec3; 3], from: Vec3, along: Vec3) -> Option<(f32, Vec3)> {
```

Not the whole crate: `bevy_ps2` at `2` also makes all the Bevy code it uses (systems,
queries, plugin set-up) larger again, about 600 KiB in Pebble Rally.

**Does a per-crate setting survive LTO?** LTO merges all crates into one before the
final optimisation, so one might expect the crate's setting to be lost. It was checked:
each function carries its crate's setting with it (LLVM's `optsize` and `minsize`
marks), and the merged optimisation respects it. The result is 40 KiB larger than plain
`"z"` for `rally`, in exchange for keeping the per-triangle code as it is today.

## 6. `Transform` laid out for VU0

This experiment is not about size. It is here because it was built in the same round,
and because it is the first Bevy patch made with the [vector units](../bevy-on-ps2.md#the-machine-in-one-page)
in mind.

**The problem.** VU0, the vector unit beside the CPU, loads four `f32`s at once from an
address that is a multiple of 16 bytes: one instruction (`lqc2`). Bevy's `Transform` has
three fields: `translation` (a `Vec3`), `rotation` (a `Quat`, four `f32`s, aligned to
16 bytes on the console) and `scale` (a `Vec3`). Rust is free to order a struct's
fields as it likes, and on the console target it put them like this (read with a
compile-time check):

| Field | Offset (bytes), Rust's own order | With `#[repr(C)]` |
|---|---|---|
| `rotation` | 0 | 16 |
| `translation` | 16 | 0 |
| `scale` | **28**: not a multiple of 16 | 32 |
| Size | 48 | 48 |

With `scale` at 28, VU0 cannot load it in one instruction.

**What was tried** (branch `exp/size-transform-layout`). A patched `bevy_transform` 0.20.1
with one line, `#[repr(C)]` on `Transform`, which keeps the fields in the order they are
declared. Each then starts on a 16-byte boundary, and the size stays 48. A compile-time
assertion in `bevy_ps2` holds the layout on the console target, and `examples/selftest` checks
and prints it when it runs: on a PC, the web and a console it finds the offsets the assertion
holds.

**Results so far.** +2 KiB. Nothing used VU0 when this was tried; it prepared for it.
Since then the engine does use VU0 (transforms passed down to children, skinning and
meshes cut at the edge of the view: [Vector maths on VU0](../vu0.md#where-the-engine-uses-vu0)), and the transform pass
loads a `Transform`'s fields in this layout, so the patch stays.

## 7. All the results

Program sizes in KiB, **measured on a Mac** (the console machine's builds are the same
to the byte where both were measured); frame times **measured on a console** (Pebble
Rally's mean work per frame over frames 100 to 700). The v0.10.1 time was taken another
way (the frame time the example prints, not a mean of 600 frames), so it does not
compare exactly with the others.

| Setting | `rally` | `quads` | `gleamway` | Frame time of `rally` on a console |
|---|---|---|---|---|
| v0.10.1 | 2647 | 2316 | | 6.6 ms |
| Every feature up front | 3099 | 2922 | 4324 | |
| Jobs, `small_app`, no builder's paths (`develop`) | 2824 | 2348 | 3707 | 7.15 ms |
| Reflection off | 2397 | 1919 | 3695 | |
| Time plugin in place | 2749 | 2275 | | |
| Input plugin in place | 2692 | 2216 | | |
| Parent check left out | 2728 | 2251 | | |
| The four together | 2109 | 1631 | 3399 | 6.96 ms |
| `opt-level = "z"` | 1586 | 1357 | 1956 | 9.68 ms |
| `"z"`, `codegen-units = 1` | 1483 | 1263 | 1816 | 9.57 ms |
| `"z"`, the frame's code kept fast | 1626 | 1387 | 1998 | 7.76 ms |
| The same, all of `bevy_ps2` kept fast | 2192 | | | 7.48 ms |
| The four together and `"z"` with the frame's code kept fast | 1288 | 1049 | 1900 | 7.60 ms |
| `Transform` with `#[repr(C)]` | +2 | +2 | | |

All in KiB of the 4096 a program may take. An empty cell is not recorded.

What was decided: the four Bevy-side changes were merged, each with what it gives up
(reflection for games that want it, `GamepadSettings`, a warning nobody saw). `"z"` did
cost a player-visible share of the frame, so the default stays as it was and the size
settings became a choice, `--opt=<setting>` ([Build settings](../build-settings.md)).

### What a program was made of in 0.11.0, by crate

After all of the above, in the default setting. Sizes in KiB by the crate each
symbol's name belongs to, from `python3 tools/size-by-crate.py` on console programs
**built on a Mac** from `develop` on 19 December 2026 (`quads` 1638 KiB, `rally`
2115 KiB in all, matching the size guard's CI figures). Generic code is counted under
the crate that defines it: a query of `bevy_ps2` over a `Transform` is `bevy_ecs` code
if its symbol says so.

| Crate | `quads` | `rally` | Note |
|---|---|---|---|
| `bevy_ecs` | 660.7 | 878.6 | The ECS, and the generic code of every system and query the game has |
| `core`, `alloc` | 252.6 | 369.1 | Rust's own library: formatting, slices, collections |
| PS2SDK and C library | 215.4 | 214.9 | The console's C libraries, linked as before |
| `bevy_ps2` | 146.0 | 260.1 | The engine's own code; more in a game that uses more of it |
| `hashbrown`, `indexmap`, `foldhash` | 144.5 | 144.5 | Hash maps, almost all of them used by `bevy_ecs` |
| `bevy_app` | 76.8 | 76.8 | |
| `bevy_time` | 22.9 | 22.9 | Its types only; the time plugin is not used ([4.2](#42-time-without-bevys-time-plugin)) |
| `bevy_transform` | 6.5 | 6.5 | Without the parent check ([4.4](#44-leaving-out-a-warning-nobody-could-see)) |
| `bevy_input` | 2.1 | 2.1 | Without reflection or its plugin ([4.1](#41-reflection-off), [4.3](#43-input-without-bevys-input-plugin)) |
| `glam` | 1.9 | 4.6 | Vector maths: only what is used |
| `bevy_reflect`, `serde` | 0 | 0 | Not in either program; the `reflect` feature brings reflection back |
| the game itself | 12.3 | 22.1 | |

Bevy's part of `quads`, with its hash maps, is about 917 KiB of the 1638. `bevy_state`
is in neither program; only the examples that use it (`gleamway`, `levels`, `menu`,
`screens`) carry it. The research behind this chapter measured Bevy another way, adding
it a layer at a time to a small test program, which counts in each layer all the code
that layer wakes up inside `bevy_ecs`; its figures (the ECS layer +542 KiB, the input
layer +672 KiB of which reflection 490) are not comparable with these, crate by crate.

## 8. Bevy's generic code, compiled once

(The change itself, with its code before and after, and everything else that differs from Bevy as
published: [What is left out of Bevy, and what is changed](what-is-changed-in-bevy.md).)

**What went wrong.** After sections 2 to 5 the engine's own examples were small enough. A real
game was not. FFNano (a third-person action game) moved to the engine's components and Bevy's
systems, and its program went from 2,689 KiB to **3,497**. No single thing had grown. The game
had about 50 systems and 170 types of component, resource and message, and Bevy writes its code
out again for each.

**Finding it.** The symbols of the program, put together by the function that made them (KiB of
the game's 3,497, on a Mac):

| What | Copies | KiB |
|---|---|---|
| Commands that insert, spawn, remove (`CommandQueue::push` closures) | 94 | 351 |
| Systems: the game's code and what fetches its parameters | 49 | 274 |
| Systems: setting one up (`initialize`) | 46 | 199 |
| Queries: finding the archetypes that match | 94 | 147 |
| Dropping values | 121 | 114 |
| Hash maps growing | 38 | 76 |
| Cloning a component | 76 | 55 |
| Registering a bundle | 43 | 49 |

One `insert` of a bundle was 6 to 7 KiB. Almost none of it depended on the bundle: it finds the
entity, finds or makes the archetype, moves the row, runs hooks and observers.

**The fix.** A generic function is cut in two. The *shell* knows the type and is a few lines.
The *body* works with ids and pointers, and there is one in the whole program. Bevy has the
pattern in places; [`patches/bevy_ecs`](../../patches/bevy_ecs/PATCH.md) uses it for inserting,
spawning, removing, registering, resources, messages, and for what a query does when there is a
new archetype.

The engine does it in its own code too. A component puts its job on the list with this:

From `crates/bevy_ps2/src/jobs.rs`:

```rust
pub fn enlist<T: 'static>(world: &mut DeferredWorld, run: Job) {
    enlist_at(world, When::Update, TypeId::of::<T>(), LAST, run);
}
```

`enlist::<T>` is written out for every component that has a job; it is one call. `enlist_at` has
no `<T>`, so it is there once.

Two smaller things went with it. Code that runs once, at the start (setting up a system,
building a schedule, a plugin's `build`), is marked `#[optimize(size)]`. And freeing memory
(`dealloc`) is a call now, not a copy in each of the thousands of places where something is
dropped.

**Results.** Console programs, KiB, default build setting. *Before* is CI's figure for the
examples; the rest was built on a Mac.

| Program | Before | After | |
|---|---|---|---|
| FFNano | 3497 | **2387** | −32 % |
| FFNano without its self-test | 3295 | **2229** | −32 % |
| `gleamway` | 3245 | **2122** | −35 % |
| `thicket` | 3214 | **2005** | −38 % |
| `city` | 3048 | **2046** | −33 % |
| `menu` | 2095 | **1437** | −31 % |
| `rally` | 1958 | **1434** | −27 % |
| `quads` | 1521 | **1186** | −22 % |
| `hello` (no Bevy) | 204 | 204 | |

What one more thing costs, tried in FFNano:

| Added | Before | After |
|---|---|---|
| A small system: one query, the clock | 7 | **4** |
| The same with `Commands`, a second query and an `insert` of its own component | 16 | **7** |
| A new kind of enemy with its thinking, and a new attack | 35 | **16** |
| The first blast in the game (`BlastOnHit`) | 53 | **26** |

**The frame did not get slower.** FFNano on a console, the same recorded run, 290 samples, the
mean of a frame's work: 19.46 and 19.47 ms before, 18.92 and 18.93 ms after. `rally`, 300 frames,
two runs each: 6.64 and 6.60 ms before, 6.63 and 6.66 after, which is the same. Why FFNano is a little
faster was not looked into; less code to keep in the 16 KiB instruction cache is a likely
reason.

**What was left alone.** Functions that came out the same, byte for byte, are still in the
program more than once: about 45 KiB before this change and 23 after it, by two counts over the
game.
The console's linker (GNU `ld`) cannot join them. `hashbrown`, the hash map, has 72 KiB in 38
copies of "make the table larger"; it is not a Bevy crate, and it is used as published.

## 9. Looking at a program's size yourself

- Every `./x ps2 <game>` build prints `elf-size: program uses N KiB of RAM (budget 4096
  KiB)` and fails over 4096 ([`tools/elf-size.py`](../../tools/elf-size.py) counts every
  part the console loads into memory: code, data and zeroed data).
- `./x pc <game> --report` and `./x ps2 <game> --report` list what a game's assets take
  against the console's budgets ([Performance](../performance.md#the-build-report)).
- `python3 tools/size-guard.py ps2` (or `web`) compares `hello`, `quads` and `rally`
  with their recorded sizes.
- `python3 tools/size-by-crate.py target/ps2/release/<game>.elf` gives a console
  program's size by crate, and given two programs, the difference by crate and the 30
  symbols that changed most.
- Every example's size, version by version: [How large the programs are](../program-sizes.md).

Back to [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md).
