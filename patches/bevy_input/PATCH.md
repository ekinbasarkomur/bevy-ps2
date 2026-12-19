# bevy_input 0.20.1, patched: the gamepad module builds without reflection

This is bevy_input 0.20.1 exactly as published on crates.io, with one change in
`src/gamepad.rs`. The workspace uses it through `[patch.crates-io]` in the top
`Cargo.toml`. Its licence files (`LICENSE-MIT`, `LICENSE-APACHE`) are unchanged.

## What changed and why

`src/gamepad.rs` imports `bevy_ecs::reflect::ReflectMessage` without a `cfg`, inside its
`use bevy_ecs::{...}` list. `bevy_ecs::reflect` exists only when bevy_ecs's
`bevy_reflect` feature is on, so bevy_input's `gamepad` feature does not build unless
its `bevy_reflect` feature is on too. Every other use of reflection in the file is
already behind `#[cfg(feature = "bevy_reflect")]`; this import was missed.

bevy-ps2 needs `gamepad` (the controllers) and does not need reflection. Turning on
bevy_input's `bevy_reflect` also turned on reflection in bevy_app, bevy_ecs and
bevy_math, and with it `App::new()`'s list of reflected types: about 427 KiB of a console
program (bevy_reflect, erased_serde, serde_core and what they use; measured on
`examples/rally`, 2824 KiB before, 2397 KiB after).

The fix moves the import behind the same `cfg` as the rest:

```diff
--- bevy_input-0.20.1/src/gamepad.rs
+++ patches/bevy_input/src/gamepad.rs
@@ -12,9 +12,10 @@
     entity::Entity,
     message::{Message, MessageReader, MessageWriter},
     name::Name,
-    reflect::ReflectMessage,
     system::{Commands, Query},
 };
+#[cfg(feature = "bevy_reflect")]
+use bevy_ecs::reflect::ReflectMessage;
 use bevy_math::ops;
```

With `bevy_reflect` on, the file is the same as before. Nothing else differs from the
crates.io source (the registry's `.cargo-ok` marker file is left out).

## Upstream status

Bevy's `main` branch (checked 2026-12-19, `crates/bevy_input/src/gamepad.rs`) still has
the import without a `cfg`. Whether an issue or pull request for it is open: not checked.
When a Bevy release has the fix, remove this folder and the `[patch.crates-io]` line.
