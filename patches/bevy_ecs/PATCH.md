# bevy_ecs 0.20.1, patched: what does not depend on a type is compiled once

This is bevy_ecs 0.20.1 as published on crates.io, changed so that a program with many
components and systems is smaller. The workspace uses it through `[patch.crates-io]` in the
top `Cargo.toml`, and `./x` hands it to a game in a folder of its own. Its licence files
(`LICENSE-MIT`, `LICENSE-APACHE`) are unchanged.

Nothing a game calls has changed: the same functions, the same order of hooks, observers and
commands, the same messages when something panics (one is worded by a shared function now).

## Why

Bevy's functions are generic, so the compiler writes each of them out for every bundle,
component, query and system of a game. Most of what they do is the same each time. A console
program may take 4 MiB, and one game (about 50 systems, and 170 types of component, resource and message) had 1,658 KiB of
bevy_ecs in it. With the patch it has about 900, and the game takes 2,387 KiB in place of 3,497.

## What changed

One pattern, many times: the generic function keeps the few lines that know the type, and
hands ids, function pointers or a `dyn` closure to a function that is compiled once
(`#[inline(never)]`).

| File in `src/` | Compiled once now |
|---|---|
| `bundle/info.rs`, `bundle/insert.rs`, `bundle/spawner.rs` | Putting a bundle's components in their storage. The bundle hands them over through `ErasedComponents`, a `dyn FnMut` |
| `world/entity_access/world_mut.rs` | `insert` and `remove` on an entity |
| `world/mod.rs` | Registering a component or a bundle, spawning, inserting a resource, putting a resource back after `resource_scope`; `World::flush` is a call |
| `query/state.rs` | Finding the archetypes a query matches; checking its access against a system's other parameters. "Is there anything new?" is still asked where the query is used |
| `query/fetch.rs` | Adding a component to a query's access, and the panic when it conflicts |
| `system/system_param.rs` | The access of `Res` and `ResMut` |
| `system/commands/` | Looking up a command's entity; handing its error on |
| `component/required.rs`, `component/register.rs` | Registering a required component |
| `message/message_registry.rs` | Putting a message in the registry |
| `entity/clone_entities.rs` | The checks before a component is cloned |

Code that runs once for each system, component or schedule is marked `#[optimize(size)]`:
`initialize`, `ComponentDescriptor::new`, the building of schedules. `#[optimize(speed)]` and
the build settings do not change that.

Two things left out because nothing uses them any more: `BundleInserter::new` and
`BundleScratchSpace::push`, both private. `world/identifier.rs` allows the one use of
`fetch_update`, whose warning cargo hides for a crate from crates.io and shows for this one.

The whole difference:

```sh
diff -ru ~/.cargo/registry/src/*/bevy_ecs-0.20.1/src patches/bevy_ecs/src
```

## What it costs

An insertion makes one or two calls through a pointer that were inlined before. FFNano's
frame on a console did not get slower
([Program size](../../docs/inside/program-size.md#8-bevys-generic-code-compiled-once)).

## How it was checked

bevy_ecs's own tests, run in a copy of this folder (`cargo test --lib`, `cargo test --doc`),
give the same result as the published crate's, test by test. In both, on a Mac with the pinned
compiler, one of the 974 library tests (`filtered_backtrace_test`) and two of the 488 in the documentation
(`with_first_name`, `with_second_name`) fail.

## Upstream

Not offered yet; whether Bevy's `main` has done some of it: not checked. Bevy does the same in
places (`register_component_checked` says so in its comment), so each row of the table
could go there as a pull request of its own. When a release has them, remove this folder and
the `[patch.crates-io]` line.
