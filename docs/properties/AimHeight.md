# `AimHeight`

Category: [Properties](README.md) › Aim and gameplay

## What it does

Lifts the point that aim assist aims at above the object's origin. A figure's origin is
at its feet; `AimHeight` = 1.2 makes the help aim at its chest.

## Where to put it in Blender

On the **object that has an [`AimTarget`](AimTarget.md) property**, beside it: Object
tab → Custom Properties → New. Without `AimTarget` on the same object it does nothing.

## Value and default

| | |
|---|---|
| Value | A number: metres above the object's origin, in the object's own space |
| Default | 0: aim at the origin |

## What it becomes in the game

The `offset` of the object's [`AimTarget`](../reference.md#aimtarget):
`Vec3::Y * AimHeight`. It is not registered by itself: the component reads it when it
is made from the `AimTarget` property. See
[Aim assist by property](../features/aim-targets.md).

## Example

In Blender, on the object `Grunt`:

```text
AimTarget = on
AimHeight = 1.6
```

In Rust, the component that comes out, and the same thing in code:

```rust
AimTarget { priority: 1.0, offset: Vec3::Y * 1.6 }

commands.spawn((enemy, AimTarget { offset: Vec3::Y * 1.2, ..default() }));
```

## Shown by

- [`aim-targets`](../examples/aim-targets.md): every target of `LVL_Range` has
  `AimHeight` = 1.6, the middle of its head: each figure is a post with a head and its
  origin at its feet. The example checks what the properties became.

## Used in

Every example in which `"AimHeight"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | `"AimHeight"` at `examples/aim-targets/make-assets.py` line 31 |  |

## Limits and messages

- Console status: built for the console, not run on one yet.
- The value must be a number: text counts as 0.
- Only up and down. For a point off to the side, set `AimTarget::offset` in code.
- The offset is in the object's own space, so it turns and scales with the object.
- It is read once, when the entity is given its properties. To change it later, change
  the component.
- The converter prints nothing for it.
- The guide: [Aim assist by property](../collision.md#aim-assist-by-property).
