# Hiding an entity and all under it

Category: [Features](README.md) › Drawing 3D and models

## What it is

`Hidden` on an entity leaves its meshes out of the picture, and those of its children,
their children and so on, until the component is removed. The entities go on moving,
animating and colliding. It is for a player the camera has come too close to, a thing
that blinks, or a model kept for later.

## Turn it on

Insert the [`Hidden`](../reference.md#hidden) component; remove it to show the entity
again. Its work is a job enlisted the first time it is used: a game that never uses it
has none of its code.

## Smallest example

```rust
use bevy_ps2::Hidden;

commands.entity(player).insert(Hidden);
// ... and to show it again:
commands.entity(player).remove::<Hidden>();
```

Hiding the player when the camera is inside its head, from the camera guide:

```rust
let near = eye.translation.distance(at.translation + Vec3::Y * 0.9) < 0.8;
if near && !hidden {
    commands.entity(player).insert(Hidden);
} else if !near && hidden {
    commands.entity(player).remove::<Hidden>();
}
```

## Settings and defaults

`Hidden` has no fields: it is there or it is not.

| Setting | What it is |
|---|---|
| `Hidden` on an entity | Its [`Mesh3d`](../reference.md#mesh3d) and every `Mesh3d` under it are not drawn |
| `Has<Hidden>` in a query | Whether an entity is hidden now |

## Blender properties

None: this is set in code.

## Example program

- [`walker`](../examples/walker.md): the character and everything under it are hidden
  when a wall brings the camera into its head; a box that starts hidden shows that what
  is under a hidden entity is left out too.

## Used in

Every example in which `Hidden` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`walker`](../examples/walker.md) | `Hidden` at `examples/walker/src/lib.rs` line 307 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. `walker` checks it on a
  PC and on the web.
- It hides meshes. A [`BlobShadow`](../reference.md#blobshadow) on a hidden entity
  stays.
- Nothing else stops: a hidden entity goes on moving, animating and colliding.

## Guide and reference

- Guide: [Cameras: 2. Keeping it out of walls](../camera.md#2-keeping-it-out-of-walls)
- Reference: [`Hidden`](../reference.md#hidden), [`Mesh3d`](../reference.md#mesh3d)
- Related features: [A camera that follows](follow-camera.md),
  [A first-person camera](first-person-camera.md), [Blob shadows](blob-shadows.md)
