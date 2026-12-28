# What is left out of Bevy, and what is changed

Part of [How Bevy runs on a PlayStation 2](../bevy-on-ps2.md). A page to look things up in, beside
the story the chapters tell.

Bevy on the console is Bevy as published, **with parts not taken, a few systems replaced, and three
crates patched**. This page lists all of it: what was done, why, what it saves, and what you
notice in your game. In short:

| | What | What it saves in `quads` or `rally` | What you notice |
|---|---|---|---|
| Not taken | [Bevy's renderer, windows, sound, assets, UI](#1-parts-never-taken) | they cannot run there | You use `Mesh3d`, `Audio`, `Text`, ... of `bevy_ps2` |
| Switched off | [Reflection](#reflection) | 427 KiB then, 398 now | No `App::register_type` unless you switch it on |
| Replaced | [`InputPlugin`](#input) | 132 KiB | `GamepadSettings` changes nothing: use `DeadZone` |
| Replaced | [`TimePlugin`](#time) | 73 to 75 KiB | Nothing |
| Left out | [The check for parents without a place](#the-check-of-parents) | 96 KiB | No warning B0004, which nothing could show |
| Replaced | [Passing transforms down](#transforms) | 10 KiB, and time | Nothing: the same places |
| Patched | [`bevy_input`](#bevy_input-one-line) | makes reflection possible to switch off | Nothing |
| Patched | [`bevy_transform`](#bevy_transform-one-line) | time | Nothing |
| Patched | [`bevy_ecs`](#bevy_ecs-generic-code-compiled-once) | 220 KiB; 856 in `gleamway` | Nothing |

The sizes are of console programs, which may take 4096 KiB. Those of 0.11.0 were measured each on its
own when it was done ([Program size](program-size.md#4-the-experiments)); 398, 220 and 856 are of 28
December 2026 ([try it](#try-changing)).

## 1. Parts never taken

Each Bevy crate is named on its own, without its default features, so nothing comes along by
accident. Those that need a graphics card, an operating system or threads are not named at all.
Which run and what stands in for the others is a table in
[Bevy on the console](bevy-on-the-console.md#2-which-parts-of-bevy-can-run-there).

## 2. Parts switched off or replaced

### Reflection

Lets a program list a struct's fields by name while it runs. Bevy's editor tools and scene files
use it; nothing in this engine does. It is a cargo feature of `bevy_ps2`, off by default. A game
that needs it asks:

```sh
./x ps2 quads --release --features=bevy_ps2/reflect
```

`quads` then takes 1575 KiB and not 1177. ([The story](program-size.md#41-reflection-off).)

### Input

Bevy's `InputPlugin` takes raw events and works out each `Gamepad` from them, with nine kinds of
message. The engine reads the controller itself and writes the `Gamepad` directly
(`input::read_controller`). `gamepad.pressed(GamepadButton::South)` works as in any Bevy game, and
so do `GamepadConnectionEvent` and `GamepadRumbleRequest`. Bevy's other gamepad messages are not
sent, and `GamepadSettings` is not looked at: a dead zone is the engine's
[`DeadZone`](../input.md#a-dead-zone-for-the-sticks).
([The story](program-size.md#43-input-without-bevys-input-plugin).)

### Time

`Ps2Plugin` sets up the clocks and the fixed steps that `TimePlugin` would, but not the system that
runs when a program exits. `Time`, `Time<Fixed>`, `FixedUpdate` and timers are Bevy's.
([The story](program-size.md#42-time-without-bevys-time-plugin).)

### The check of parents

Bevy prints warning B0004 when a child's parent has no `GlobalTransform`. It prints through a
logger, and no platform here has one. **So nothing tells you of that mistake:** a child that does not
follow its parent usually has a parent spawned without a `Transform`.
([The story](program-size.md#44-leaving-out-a-warning-nobody-could-see).)

### Transforms

`GlobalTransform` is worked out by the engine's own system in place of Bevy's two. The results are
the same; what did not move costs nothing. How it goes about it, with its code:
[Bevy on the console](bevy-on-the-console.md#transforms-bevys-minus-a-walk-through-everything).

## 3. Crates that are patched

A patched crate is a copy of the published one in `patches/`, with the change made in it. The top
`Cargo.toml` puts it in the published one's place:

```toml
[patch.crates-io]
bevy_ecs = { path = "patches/bevy_ecs" }
bevy_input = { path = "patches/bevy_input" }
bevy_transform = { path = "patches/bevy_transform" }
```

A game in a repository of its own gets them too: `./x` hands them to cargo. Each folder has a
`PATCH.md` with the whole reason and how to see the difference.

### `bevy_input`: one line

One `use` of a reflection type was not behind the guard that the rest of the file has, so the
gamepad part did not build with reflection off
([`PATCH.md`](../../patches/bevy_input/PATCH.md)).

### `bevy_transform`: one line

`#[repr(C)]` on `Transform`. Its three fields then each begin at a multiple of 16 bytes, and the
console's vector unit 0 loads each with one instruction
([VU0](../vu0.md), [`PATCH.md`](../../patches/bevy_transform/PATCH.md)).

### `bevy_ecs`: generic code compiled once

**The problem.** A generic function is a pattern. The compiler writes it out once for every type it
is used with. Registering a component is the same work for every component, but a game with 170
types had 170 copies of it, and as many of inserting, spawning and the rest.

As Bevy has it, all of this is written out for each `T`:

```rust
pub fn register_component<T: Component>(&mut self) -> ComponentId {
    if let Some(id) = self.component_id::<T>() {
        return id;
    }
    self.components_registrator().register_component::<T>()
}
```

**The change.** The function is cut in two:

From `patches/bevy_ecs/src/world/mod.rs`, lines 330-360:

```rust
    pub fn register_component<T: Component>(&mut self) -> ComponentId {
        self.register_component_erased(
            TypeId::of::<T>(),
            ComponentDescriptor::new::<T>,
            T::register_required_components,
            ComponentHooks::update_from_component::<T>,
        )
    }

    /// [`register_component`](Self::register_component) without the component's type, so that a
    /// program has it once. The functions are the component's own.
    #[inline(never)]
    fn register_component_erased(
        &mut self,
        type_id: TypeId,
        descriptor: fn() -> ComponentDescriptor,
        register_required_components: fn(ComponentId, &mut RequiredComponentsRegistrator),
        update_from_component: fn(&mut ComponentHooks) -> &mut ComponentHooks,
    ) -> ComponentId {
        // This is a hot path, so return early to avoid the `Vec::new` in `ComponentsRegistrator`
        if let Some(id) = self.components.get_id(type_id) {
            return id;
        }

        self.register_component_unqueued(
            type_id,
            descriptor,
            register_required_components,
            update_from_component,
        )
    }
```

- The first half still has a `<T>`. All it does is look up what is special about `T`: its number
  (`TypeId`) and three functions of its own. It is a handful of instructions for each component.
- The second half has no `<T>`. It gets those as ordinary values, so there is one of it in the whole
  program.
- `#[inline(never)]` matters. Without it the compiler may copy the second half back into every first
  half, and nothing is won.

The same cut was made wherever a game has many copies:

| What | The first half keeps | The second half, once in a program |
|---|---|---|
| `insert`, `remove`, `spawn` | Handing over each component of the bundle | Finds the entity and its new table, moves the row, runs hooks and observers |
| Resources | Making the value | Finds or makes the entity that holds it, puts it in |
| Queries | Going through the matches | Finds which tables match, checks for conflicts with other parameters |
| Commands | The closure with your values | Looks up the entity, hands an error on |
| Messages, required components, cloning | The type's own functions | The registry, the checks |

Code that runs once at the start (setting up a system, building a schedule) is marked
`#[optimize(size)]` as well.

**What it does not change:** what you call, the order in which hooks, observers and commands run, and
the results of Bevy's own tests. **What it costs:** an insertion makes one or two more calls through
a pointer. No frame that was measured got slower.
([All the measurements](program-size.md#8-bevys-generic-code-compiled-once),
[`PATCH.md`](../../patches/bevy_ecs/PATCH.md) with the list of files.)

**You can use the same cut in your own game.** A generic helper of yours that is used with many types
is worth it as soon as it has more than a few lines:
[How to keep a game small](../optimise/program-size.md#how-to-keep-a-game-small).

## Try changing

Each was built for the console on 28 December 2026 (`git checkout Cargo.toml` puts it back). None is
a way to run a game; they show what each part is worth.

| Change | What happens |
|---|---|
| Nothing | `quads` 1177 KiB, `gleamway` 2127 |
| Take the line `bevy_ecs = ...` out of `[patch.crates-io]` | `quads` 1397 KiB, `gleamway` 2983. The more types a game has, the more the patch is worth |
| Take out `bevy_input = ...` | It does not build: ``unresolved import `bevy_ecs::reflect` `` |
| Take out `bevy_transform = ...` | It does not build: an `assertion failed` in the engine, which checks where the fields of `Transform` lie |
| `./x ps2 quads --release --features=bevy_ps2/reflect` | 1575 KiB |

## The rule, and a new version of Bevy

**A patch is small, explained, and of a kind that Bevy could take.** `bevy_input` and `bevy_transform`
differ by one line. `bevy_ecs` is the exception in size, 25 files, but it is one idea repeated, and no
function a game calls has changed.

The price is paid when Bevy brings out a version. For each patch: take the new published crate,
look whether Bevy has done the same by now (then the folder goes), else make the change again, run the
crate's own tests against the published ones, and build the three programs of the
[size guard](../testing.md#the-size-guard). For `bevy_ecs` that is real work, to be planned for.
None of the three has been offered to Bevy yet.
