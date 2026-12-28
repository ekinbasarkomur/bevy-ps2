# 2. Bevy on the console

Part of [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md). Previous chapter:
[Rust on the R5900](rust-on-the-r5900.md). Next: [Drawing without a graphics API](drawing.md).

The [first chapter](rust-on-the-r5900.md) ended with Rust running on the console. This
one puts Bevy on top. It happened in versions 0.3.0 (Bevy's core runs) and 0.4.0 (a
Bevy game with a controller and a picture), both **verified on a console**.

## 1. Bevy in a few lines

Bevy organises a game as an **ECS**, an *entity component system*:

- An **entity** is a thing in the game: a player, a coin, a camera. It is only a number.
- A **component** is a piece of data attached to an entity: a `Transform` (where it is),
  a `Quad` (a coloured rectangle to draw), a `Velocity` of the game's own.
- A **system** is an ordinary Rust function that Bevy calls every frame, with the
  components it asks for. "Every entity with a `Transform` and a `Velocity`: move it."
- A **resource** is data there is one of: the time, the score, the display.
- An **`App`** holds all of it, and **plugins** add to an `App` in one go.

A whole Bevy program for the console, as in the crate's own documentation
([`crates/bevy_ps2/src/lib.rs`](../../crates/bevy_ps2/src/lib.rs)):

```rust
#![no_std]
use bevy_app::prelude::*;
use bevy_ecs::prelude::*;
use bevy_math::Vec2;
use bevy_ps2::{Color, Ps2Plugin, Quad};
use bevy_transform::components::Transform;

ps2_rt::entry!(main);

fn main() {
    App::new().add_plugins(Ps2Plugin).add_systems(Startup, setup).run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Quad { size: Vec2::splat(64.0), color: Color(255, 200, 40) },
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}
```

Everything above `Ps2Plugin` is plain Bevy and would read the same in a PC game. That
is the point of the project: the game is written against Bevy, and the console is the
plugin's business.

Each frame Bevy runs its systems in a fixed order of **schedules**: `First`,
`PreUpdate`, `Update` (where a game's own systems usually go), `PostUpdate` and `Last`.
The engine puts its own work into those (see [section 5](#5-ps2plugin-what-it-adds-to-an-app)).

## 2. Which parts of Bevy can run there

**The problem.** "Bevy" is not one library but dozens of crates. Most of a usual Bevy
game is made of parts that cannot work on a PS2: the renderer talks to a graphics card
through wgpu (Vulkan, Metal, DirectX), windows come from winit, sound from cpal, files
from an asset server built on threads and `std`. None of those exist on the console.

**What was found.** Bevy's core crates can be built without `std` when their default
features are turned off, and they do not need any of the rest. Version 0.3.0 proved it
on a console: Bevy's `App` and ECS running, measured with `examples/ecs-bench`.

**What was done.** Each Bevy crate is named on its own, with `default-features = false`
and only the features the console can have (from
[`crates/bevy_ps2/Cargo.toml`](../../crates/bevy_ps2/Cargo.toml)):

```toml
bevy_app = { version = "0.20", default-features = false, features = ["critical-section"] }
bevy_ecs = { version = "0.20", default-features = false, features = ["critical-section"] }
bevy_time = { version = "0.20", default-features = false, features = ["critical-section"] }
bevy_transform = { version = "0.20", default-features = false, features = ["critical-section", "libm", "bevy-support"] }
bevy_math = { version = "0.20", default-features = false, features = ["alloc", "libm"] }
```

| Runs on the console (as published, but for three patched crates: see [What is left out of Bevy, and what is changed](what-is-changed-in-bevy.md)) | What it does |
|---|---|
| `bevy_ecs` | Entities, components, systems, resources, queries, messages |
| `bevy_app` | `App`, plugins, schedules |
| `bevy_time` | `Time`, timers, `FixedUpdate`. Its types and systems are used; the plugin sets them up itself instead of adding Bevy's `TimePlugin` ([section 5](#5-ps2plugin-what-it-adds-to-an-app)) |
| `bevy_input` (its `gamepad` part) | `Gamepad`, buttons, sticks, rumble requests. Its types are used; Bevy's `InputPlugin` is not |
| `bevy_transform` | `Transform`, `GlobalTransform`, parents and children |
| `bevy_math`, `bevy_curve` | Vectors, matrices, easing curves (vectors come from the `glam` crate) |
| `bevy_platform` | The pieces of a platform Bevy needs: time, locks, hash maps |
| `bevy_state` | Game states, for the games that add it (not part of the plugin; `screens`, `bricks` and others passed on a console with it) |

| Does not run there | Replaced by the engine's own |
|---|---|
| The renderer (`bevy_render`, `bevy_pbr`, `bevy_sprite`, wgpu) | `bevy_ps2`'s renderer, writing the graphics chip's registers ([chapter 3](drawing.md)) |
| Windows (`bevy_winit`) | None needed: the console has a TV. On a PC, a small window of the engine's own |
| Sound (`bevy_audio`) | `ps2-audio`: a software mixer and the console's sound driver; the `Audio` resource |
| Assets (`bevy_asset`) and scenes (`bevy_scene`, `bevy_gltf`) | `ps2_rt::fs`, files prepared on the computer before the build, and `Scenes` |
| User interface (`bevy_ui`, `bevy_text`) | `Text`, fonts, and the `UiPlugin` of `bevy_ps2` |
| Logging (`bevy_log`) | `ps2_rt::println!` |

The [roadmap](../ROADMAP.md#known-limits-and-risks) puts it in one line: "Bevy's full
feature set will not fit: reflection, scenes, the stock renderer, UI and audio need
`std` or far more memory. This project uses Bevy's core and supplies its own plugins."

## 3. The two features every Bevy crate needs here

### `critical-section`: atomics without the instructions

**The problem.** Bevy's ECS uses atomic operations (counters that can be changed safely
from several threads) and reference-counted pointers. On the R5900 there are no atomic
read-modify-write instructions ([chapter 1](rust-on-the-r5900.md#6-atomics-on-a-cpu-without-them)).

**What was done.** Bevy's crates have a `critical-section` feature: with it, they take
their atomics from `portable-atomic`, which in turn takes the runtime's critical section
(interrupts off for a few instructions). The feature is on in every Bevy crate the
engine names, as in the lines above. On a PC the same crate is backed by the standard
library instead, so the same Bevy code builds for all three platforms.

### `libm`: maths without a maths library

**The problem.** `f32::sin`, `f32::sqrt` and the like belong to `std`, because on a PC
they come from the operating system's maths library. In `no_std` they do not exist, and
`bevy_math` and `bevy_transform` need them.

**What was done.** Their `libm` feature uses [`libm`](https://crates.io/crates/libm), a
pure-Rust port of the C maths library. It works the same everywhere, which helps when
PC and console have to agree. For code that runs every frame, the runtime has faster
versions of a few (`ps2_rt::float::{sin, cos, atan2}`, `ps2_rt::float::sqrt`), because
the usual ones work in `f64`, which the console does in slow software.

## 4. One update per TV frame: the runner and the clock

### The runner

**The problem.** On a PC, Bevy's default runner loops as fast as it can, or waits for
the window system. On the console there is no window system. And a game that should
move smoothly must update exactly once for each picture the TV shows: 50 times a second
on a PAL console, 60 on NTSC.

**What was done.** Bevy lets a plugin set the function that runs the loop
(`App::set_runner`). The engine's is a few lines
([`crates/bevy_ps2/src/runner.rs`](../../crates/bevy_ps2/src/runner.rs)):

```rust
pub fn run(mut app: App) -> AppExit {
    app.finish();
    app.cleanup();
    loop {
        app.update();
        ps2_rt::platform::check_stack();
        if let Some(exit) = app.should_exit() {
            return exit;
        }
    }
}
```

The pacing is in the last system of each frame, `present`, which waits for the TV's
vertical blank (the moment between two pictures), then shows the picture just drawn.
The wait sleeps on a semaphore, so the CPU is free for the rest of the console
([chapter 1](rust-on-the-r5900.md#7-living-with-the-consoles-kernel)). After every
frame the runner also checks a guard word at the end of the 128 KiB stack: a stack
overflow on the console is reported as a panic at the next frame.

On the web a page may never block, so there `run` returns at once and the page's
JavaScript calls an exported function, `ps2_frame`, once per TV frame instead
([chapter 4](three-platforms.md)).

### The clock

**The problem.** Bevy's `Time` resource asks the platform "how long since the start?".
On a PC that comes from the operating system's clock. The console has no such call that
Bevy knows.

**What was found.** The R5900 counts its cycles in a register (COP0 register 9,
"Count"), 294,912,000 a second. It is 32 bits wide, so it wraps round to zero about
every 14.5 seconds. And Bevy (through `bevy_platform`) lets a program hand it a function
that answers the question: `Instant::set_elapsed`.

**What was done.** The answer keeps a 64-bit total, to which each call adds the cycles
since the previous call; Bevy calls far more often than every 14.5 seconds, so a wrap is
never missed (from [`crates/bevy_ps2/src/time.rs`](../../crates/bevy_ps2/src/time.rs)):

```rust
fn elapsed() -> Duration {
    let total = unsafe {
        let now = cycles();
        CLOCK.1 += now.wrapping_sub(CLOCK.0) as u64;
        CLOCK.0 = now;
        CLOCK.1
    };
    let per_second = CYCLES_PER_SECOND as u64;
    let nanos = (total % per_second) * 1_000_000_000 / per_second;
    Duration::new(total / per_second, nanos as u32)
}

pub fn install() {
    unsafe {
        CLOCK = (cycles(), 0);
        Instant::set_elapsed(elapsed);
    }
}
```

**What was found next** (0.4.0, measured on a console): Bevy's `Time` agrees with the
number of TV frames shown. A later choice, `Clock::Frame`
([Display options](../display.md)), makes each update advance the clock by exactly one
TV frame, using Bevy's own `TimeUpdateStrategy::ManualDuration`: the same numbers in
every run on every platform. It has passed on a PC, on the web and on a console (`display`).

## 5. `Ps2Plugin`: what it adds to an `App`

A Bevy plugin is a type with a `build` function that receives the `App`. `Ps2Plugin`'s
([`crates/bevy_ps2/src/lib.rs`](../../crates/bevy_ps2/src/lib.rs)), in order:

1. Installs the clock above, and makes sure no controller is left rumbling however the
   program ends.
2. Sets up what three of Bevy's plugins would, without adding them: the clocks and
   fixed steps of `TimePlugin`, the `Gamepad`s of `InputPlugin` (filled in by the
   engine's own system, see [Input](../input.md) and
   [Performance](../performance.md) for why), and the engine's own version of Bevy's
   transform plugin (below).
3. Opens the screen (PAL or NTSC, as the console is set or as the game asked), and
   inserts the resources a game may ask for: the `Display`, `ClearColor`, `FrameStats`,
   `Meshes`, `Scenes`, `Audio` and others.
4. Adds the systems every game needs, in Bevy's schedules:

| Schedule | System | What it does |
|---|---|---|
| `First` | `input::read_controller` | Reads both controller ports and tells Bevy what changed |
| `PreUpdate` | `jobs::run_early` | Jobs of features in use that must run before the game: level switches, the action map, then each entity's `ActionState` from it |
| `Update` | the game's own systems | |
| `PostUpdate` | `jobs::run` | Jobs that move things: animations, tweens, timers ([chapter 5](program-size.md#2-the-fix-features-become-jobs)) |
| `PostUpdate` | Bevy's transform propagation (the engine's version) | Works out each entity's place in the world from its parents |
| `PostUpdate` | `jobs::run_late` | Jobs that need those places: cameras, bones, colliders, sounds in the world |
| `Last` | `render::draw`, `audio::play`, `render::present` | Draws the frame, mixes its sound, waits for the TV and shows it |
| `Last` | `input::rumble` | Drives the controllers' motors |

5. Sets the runner.

The same frame from a game's side (where its systems go, and what they see of the
engine's work) is in [The engine's place in the frame](../lifecycle/engine.md).

### The controller as a Bevy `Gamepad`

The controller is read through PS2SDK's controller library (`ps2-pad`), and each change
is written straight into Bevy's `Gamepad` component by the engine's own system
(`input::read_controller`, in `First`). A game asks `gamepad.pressed(GamepadButton::South)` for ✕, as it
would on a PC with any gamepad ([Input](../input.md)).

Bevy's own filter for gamepads (`GamepadSettings`) is not used. Its default dropped stick
changes smaller than 0.01, which is more than one step of a PS2 stick, so the smallest
movements of a stick were lost. Writing the `Gamepad` directly lets every step through: sticks
are reported as the controller sends them, and any button with a value above 0 counts as
pressed. A `GamepadSettings` component on the entity changes nothing; a game that wants a dead
zone sets the engine's own ([Input: a dead zone for the
sticks](../input.md#a-dead-zone-for-the-sticks)). Its checks passed on a console (`players`).

### Transforms: Bevy's, minus a walk through everything

**The problem.** Every entity has a `Transform` (where it is, relative to its parent)
and a `GlobalTransform` (where that puts it in the world). Bevy's plugin keeps the
second up to date. It has two versions of that work: one for several CPU cores, which
skips trees of entities in which nothing moved, and one for a single core, which walks
every tree every frame. The PS2 gets the single-core one. Pebble Rally's level has
about 300 objects that never move, and they were all gone through every frame.

**What was done** (0.10.0). The engine registers Bevy's own systems for this, except
the propagation, which is replaced by the single-core version with the skipping put back
([`crates/bevy_ps2/src/transform.rs`](../../crates/bevy_ps2/src/transform.rs)). Bevy
already marks which trees changed; only those are walked. The results are the same as
Bevy's.

**What was found:** 0.4 ms less a frame in Pebble Rally, **measured on a console**.

**What was left** (found in 0.13). A tree in which *anything* moved was still walked: each child of
its root was asked whether it had changed. A level is one object with hundreds of children. Put a
knight under it, and each step of the knight had the whole level asked.

Now one system does it, in two passes. It goes **up** from everything that changed and writes down
what it passes:

From `crates/bevy_ps2/src/transform.rs`, lines 122-129:

```rust
/// What changed in this frame, and all that is above it.
#[derive(Default)]
struct Marked {
    /// The entities without a parent.
    roots: Vec<Entity>,
    /// (parent, entity) of the others, in the order of the parents.
    under: Vec<(Entity, Entity)>,
}
```

Then it goes **down** from `roots`. Under an entity whose place came out different, all children are
worked out again. Under one that stayed where it was, only those in `under` are visited; the
others are not even asked. The knight costs its own bones.

| Passing places down, action game with 250 level objects, a frame *(console)* | |
|---|---|
| Before | 0.67 ms |
| Now | 0.40 ms |

**What this means for your game:** a thing that stands still is free, wherever it hangs. Writing a
`Transform` every frame is not, even with the same value: Bevy marks it as changed. Write only what
moves.

## 6. The first measurements

From `examples/ecs-bench` and `examples/quads`, **measured on a console** (0.3.0 and
0.4.0; [Performance](../performance.md#what-things-cost)):

| What | Time |
|---|---|
| An empty Bevy `App::update()` | 297 µs a frame, of 20,000 |
| 1000 entities, one movement system | 504 µs a frame |
| 5000 entities, one movement system | 1137 µs a frame: about 170 ns an entity |
| Spawning an entity with two components | 4 µs |
| 502 quads with three systems, input and drawing (`quads`) | 2.8 ms a frame |

And for memory: an empty `App` uses 43 KB of heap, 5000 entities 693 KB, out of 26 MiB.

So Bevy's ECS is not the problem on this console: an empty frame costs about 1.5 % of
the frame's time. What is expensive is what a game does per entity, and drawing. The
size of the program turned out to be the harder limit: see
[chapter 5](program-size.md).

The [next chapter](drawing.md) is about drawing.
