# Placing copies of a prop

In Godot you instance a saved scene into another. In Blender the same thing is a
**collection instance**: **Add → Collection Instance → PROP_Lamp**. This page says
what the export makes of one, and what the add-on does so that the game gets a copy
and not a duplicate.

Example: `Lamp.A` and `Lamp.B` in [`examples/workflow`](../examples.md#workflow).

## The short version

1. Make the prop: a collection `PROP_Lamp`, its root object carrying the defaults
   ([Copies and what they may change](overrides.md)).
2. Place copies in the level's collection: **Add → Collection Instance**, or
   **Add → bevy-ps2 → Lamp** if a kind looks like that prop.
3. Set a field on a copy to change that copy.
4. Export with **Export for bevy-ps2**. In the game each copy is the prop, spawned at
   the copy's place.

## What Blender exports for a collection instance

This was tried with Blender 5.1's glTF exporter:

- The instance becomes **an empty** with the instance's name, its place and its own
  custom properties.
- Under it comes **a full copy of the collection's objects**, meshes and all, once
  for each instance.
- **Nothing in the file says which collection it was.** (With the exporter's option
  "Full Collection Hierarchy" the copy is not expanded, but the collection is still
  not named.)

So by itself an instance would reach the game as loose objects: the meshes stored
again for every copy, no shared prop, and no way to hand the copy's values to it.

## What the add-on and the converter do about it

The add-on writes on each instance what Blender leaves out, as two ordinary custom
properties:

| Property | Value | Read by |
|---|---|---|
| `InstanceOf` | The collection's whole name: `PROP_Lamp` | The converter only. It is not kept in the scene file |
| `PropSpawn` | The prop's name: `Lamp` | The game: the engine's `PropSpawn` spawns that prop there |

It does so when you press **Mark copies** (Scene / Game tab), on every save, and on
**Export for bevy-ps2**. **Add → bevy-ps2** writes them at once. **Check scene** lists
an instance that is not marked yet.

The converter, seeing an empty with `PropSpawn` or `InstanceOf`, **leaves out the
copy under it**: the empty's children named like the top-level objects of that
collection's own file (`props/PROP_Lamp.glb`, which must be exported too), and the
meshes and materials nothing else uses. The level's file then has one small object a
copy, and the game spawns the shared prop.

```
gltf2scene: target/assets/workflow/levels/LVL_Yard.scn: 14 objects, 9 meshes, ...
```

The example checks it at run time: the whole game has two objects called `Lamp.Head`
(one for each spawned copy), not four.

Typing the properties by hand works the same: an empty with `PropSpawn` = `Lamp` is
a copy whether or not it is a collection instance. That is all the add-on writes.

## A kind's figure, shown in Blender

A guard is an empty with `Kind` = `Guard`; its figure is loaded by the game
(`Model::character("Guard")` in `Guard::setup`). An empty is hard to place by eye, so a kind
can say what it looks like:

```rust
// examples/workflow/src/kinds/guard.rs
KindInfo::new(Self::NAME).model("CH_Guard")
```

**Add → bevy-ps2 → Guard** then makes a collection instance of `CH_Guard` with
`Kind` = `Guard` and `InstanceOf` = `CH_Guard`, and **no** `PropSpawn`: the copy is
only to look at, the converter leaves it out, and the kind loads the figure. The Role
section says "Shown as CH_Guard, which its kind loads in the game".

The rule the add-on goes by: an instance gets `PropSpawn`, unless its own `Kind` names
that collection as its `model` and the collection's root is not of that kind already.

| What you add | The .blend has the collection | You get |
|---|---|---|
| **Add → bevy-ps2 → Lamp** (`model("PROP_Lamp")`, and the root of `PROP_Lamp` has `Kind` = `Lamp`) | yes | A plain copy: `InstanceOf`, `PropSpawn` = `Lamp`. No `Kind` of its own: the prop's root has it |
| **Add → bevy-ps2 → Guard** (`model("CH_Guard")`, the root of `CH_Guard` has no kind) | yes | A copy to look at: `Kind` = `Guard`, `InstanceOf`. No `PropSpawn` |
| **Add → bevy-ps2 → Crate** (no model) | | An empty in the kind's shape (a cube, 0.4) with `Kind` = `Crate` |
| Any kind with a model | no | An empty in the kind's shape and colour |

New objects go into the active collection, at the 3D cursor.

## Characters

A `CH_` collection instance gets `InstanceOf` and is left out of the level the same
way; `PropSpawn` is for props only. Place characters through a kind that inserts
`Model::character("Name")`, with `.model("CH_Name")` to see them in Blender.

## Try changing

| Do | What happens |
|---|---|
| **Add → Collection Instance → PROP_Lamp**, then **Check scene** | "a copy of PROP_Lamp that does not say so yet: press Mark copies (the export does it too)" |
| Press **Mark copies** | The instance has `InstanceOf` = `PROP_Lamp` and `PropSpawn` = `Lamp`; the check is clean |
| Export the level but not `PROP_Lamp` | The converter notes: "PROP_Lamp was not found beside this file, so the objects under it are kept as they are". **Export for bevy-ps2** exports every collection, so this happens only with a hand-made export |
| Set `Brightness` on one instance | That copy's lamp has it; see [Copies](overrides.md) |

Next: [Levels of detail from the panel](addon-lod.md)
