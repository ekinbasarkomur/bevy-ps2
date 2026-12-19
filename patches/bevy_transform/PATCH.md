# bevy_transform 0.20.1, patched

A copy of `bevy_transform` 0.20.1 as published on crates.io, with one change. The
workspace `Cargo.toml` uses it through `[patch.crates-io]`. The licence files
(`LICENSE-MIT`, `LICENSE-APACHE`) are the crate's own, unchanged.

## What changed

`Transform` gets `#[repr(C)]`, so its fields are laid out in the declared order:

| Field | Offset before (Rust's own layout) | Offset after (`repr(C)`) |
|---|---|---|
| `translation: Vec3` | 16 | 0 |
| `rotation: Quat` | 0 | 16 |
| `scale: Vec3` | 28 | 32 |
| size, alignment | 48, 16 | 48, 16 |

The "before" offsets were read on the console target with a compile-time assertion; the
"after" offsets are checked at compile time on the console (`crates/bevy_ps2/src/transform.rs`)
and at run time on console, PC and web (`examples/selftest`). PC (macOS arm64) and web
print the same numbers as the console.

## Why

On the console glam's `Quat` is 16-byte aligned (its `scalar-math` feature is off), so
`Transform` is 48 bytes either way. Rust's own layout puts `rotation` first and leaves
`scale` at offset 28, which is not a 16-byte boundary. With `repr(C)` each of the three
fields starts on a 16-byte boundary (the fourth lane after each `Vec3` is padding), so
code for the vector unit VU0 can load each one with a single quadword load (`lqc2`).
Nothing uses that yet: this prepares for it. The size stays the same.

## Diff

```diff
--- bevy_transform-0.20.1/src/components/transform.rs
+++ patches/bevy_transform/src/components/transform.rs
@@ -83,6 +83,7 @@
     all(feature = "bevy_reflect", feature = "serialize"),
     reflect(Serialize, Deserialize)
 )]
+#[repr(C)]
 pub struct Transform {
     /// Position of the entity. In 2d, the last value of the `Vec3` is used for z-ordering.
     ///
```

`GlobalTransform` is not changed: it wraps glam's `Affine3A`, which is already `repr(C)`
with four 16-byte-aligned columns (64 bytes, `matrix3` at 0, `translation` at 48).

## Upstream

Bevy's `main` branch (checked 2026-12-19) has no `repr(C)` on `Transform`. A pull
request adding a feature flag for `repr(C)` on Bevy types (bevyengine/bevy#14362, for
issue #14172) was closed without being merged; the discussion there was about glam's
SIMD types and FFI, not this alignment question.
