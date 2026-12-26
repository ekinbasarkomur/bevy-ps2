# Many copies of one mesh

Category: [Features](README.md) › Drawing 3D and models

## What it is

Two ways to draw hundreds of the same thing for less than hundreds of entities.
`Instances` is one entity that holds the places of all its copies, for copies that move,
come and go. `Mesh::repeated` makes one mesh out of a copy at each place, for scenery
that never moves.

## Turn it on

Spawn an [`Instances`](../reference.md#instances) component with a `Transform`; its work
is a job enlisted when the first one appears, so it costs nothing unless used. Or call
`mesh.repeated(&places)` on a [`Mesh`](../reference.md#mesh) and draw the result with an
ordinary `Mesh3d`.

## Smallest example

```rust
let mut posts = Instances::new(Mesh3d::new(post, Color(120, 90, 60)), 64);   // room for 64
for n in 0..40 {
    posts.push(Transform::from_xyz(n as f32 * 1.5, 0.0, 0.0));
}
commands.spawn((posts, Transform::default()));

// Scenery that never moves: one mesh with a copy at each place.
let patch = meshes.get(tuft).unwrap().repeated(&places);
let patch = meshes.add(patch);
commands.spawn((Mesh3d::new(patch, Color(255, 255, 255)), Transform::default()));
```

## Settings and defaults

| Setting | What it is |
|---|---|
| `Instances::new(mesh: Mesh3d, capacity)` | Room for `capacity` copies; it never grows |
| `Instances::at(mesh, &[Transform])` | Exactly these copies |
| `push(place)` | One more copy: its number, or `None` when full |
| `set(index, place)`, `swap_remove(index)`, `clear()` | Moves a copy; takes one out (the last one takes its number); takes all out |
| `places()`, `len()`, `capacity()` | What it holds |
| `scenes.mesh_named(scene, name)` | The `Mesh3d` of a Blender object, to make copies of |
| `mesh.repeated(&[Transform])` | A new `Mesh` with a copy of this one at each place |

Each copy's place is relative to the entity's `Transform`.

## Blender properties

None: this is set in code. The places can come from a level's
[markers](../properties/marker-names.md).

## Example program

- [`extras`](../examples/extras.md): a field of 120 crates that is one entity.

## Used in

Every example in which `Instances` or `.repeated` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `Instances` at `examples/extras/src/lib.rs` line 228; `.repeated` at line 493 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. None of the three ways
  (entities, `Instances`, one mesh) has been measured on a console.
- `Instances` saves the entities (about 170 ns a frame each on a console, and a
  `Transform` passed down). It does **not** save the hand-off to the vector unit, which
  stays one per copy in view.
- `Mesh::repeated` pays the fixed cost per 110 triangles instead of per copy. It costs
  memory (144 bytes a triangle for every copy), and its copies are in view or out of it
  together: make one per patch of ground, not one for the level.
- On a PC, 500 crates took 417 µs to queue as entities, 397 µs as one `Instances` and
  105 µs as one mesh. A PC is not a console: read it for where the cost is.
- `Instances` does not combine with a `Lod` or a `Skin`.

## Guide and reference

- Guide: [More for models: 6. Many copies](../models.md#6-many-copies)
- Reference: [`Instances`](../reference.md#instances), [`Mesh`](../reference.md#mesh),
  [`Scenes`](../reference.md#scenes), [`FrameStats`](../reference.md#framestats)
- Related features: [3D meshes, a camera and a light](meshes.md),
  [Level of detail by distance](lod.md), [Billboards](billboards.md)
