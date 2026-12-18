# Patched crates for the physics trial

Four crates from crates.io, copied here and changed so that Rapier builds for the
PlayStation 2. They exist on the branch `feat/physics-trial-rapier` only, for
`examples/trial-rapier` ([the physics trial](../../docs/physics-trial.md)). Nothing in
the engine depends on them, and this branch is not meant to be merged.

| Folder | Crate | Licence | Licence text here |
|---|---|---|---|
| `downcast-rs/` | downcast-rs 2.0.2 | MIT or Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE` (as published) |
| `parry3d/` | parry3d 0.31.1 | Apache-2.0 | `LICENSE` (from the project's repository; the published crate has none) |
| `rapier3d/` | rapier3d 0.36.1 | Apache-2.0 | `LICENSE` (from the project's repository, tag v0.36.1) |
| `rstar/` | rstar 0.13.1 | MIT or Apache-2.0 | `LICENSE-MIT`, `LICENSE-APACHE` (from the project's repository) |

The root `Cargo.toml` points cargo at them with `[patch.crates-io]`, so they replace the
published crates for everything in the workspace. That includes Bevy, which uses
downcast-rs.

## Why

The console's CPU has no compare-and-swap instruction, so Rust's `alloc::sync::Arc` does
not exist for it. Rapier 0.36.1 and Parry 0.31.1 call themselves `no_std` but need
`Arc`; as published they stop with

```text
error[E0432]: unresolved import `__alloc::sync`
   --> downcast-rs-2.0.2/src/lib.rs:183:14
```

## What was changed

107 changed lines in 24 files. `patches.diff` is the whole record: a `diff -ru` of the
published crates (`upstream/…`) against these folders (`patched/…`), with the paths of
the machine it was made on shortened. In words:

1. **parry3d, rapier3d, rstar:** `alloc::sync::Arc` became `portable_atomic_util::Arc`,
   and each `Cargo.toml` gained `portable-atomic` and `portable-atomic-util` as
   dependencies.
2. **rapier3d's solver:** `core::sync::atomic` became `portable_atomic`.
3. **downcast-rs:** downcasting of `Arc` was removed. Neither Rapier nor Parry uses it,
   and neither does Bevy as this project builds it.
4. **parry3d's `Cargo.toml`:** `indexmap` without default features, which the
   `enhanced-determinism` feature needs to build without `std`. The trial does not
   switch that feature on.

Since then, one line was added at the top of each of the 24 changed files saying that
the file was changed and pointing here (the Apache licence asks for such a notice).
That line is not in `patches.diff`. Nothing else differs from the published crates.

## The compiler switch that goes with it

Rapier keeps shapes as `Arc<dyn Shape>`. `portable_atomic_util::Arc` can turn an
`Arc<Ball>` into an `Arc<dyn Shape>` only when it is compiled with
`--cfg portable_atomic_unstable_coerce_unsized`, which needs a nightly compiler (this
project pins one). On this branch `.cargo/config.toml` passes that switch to
portable-atomic-util alone, as a per-package profile flag
(`[profile.<name>.package.portable-atomic-util] rustflags`, with
`[unstable] profile-rustflags = true`). `./x` is unchanged. Bevy also uses
portable-atomic-util, so the first build on this branch compiles nearly everything
again, for every platform.

## Where this came from

The physics engine report for this project (not in this repository) tried Rapier for
the console, found the failure above and made these patches. Its estimate for the
patched engine on a console is 9.6 ms a step for a pile of ten bodies, which is why
this is a trial and not a dependency.
