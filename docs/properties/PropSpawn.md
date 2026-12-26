# `PropSpawn`

Category: [Properties](README.md) › Level and spawning

## What it does

A prop appears at the object: the level itself says which prop goes where, with no
code. One empty per lantern, each naming the prop `Lantern`.

## Where to put it in Blender

On an **object** of a level, usually an empty: Object tab → Custom Properties → New,
type **String**. The prop is a [`PROP_<Name>`](PROP.md) collection exported to
`assets/props/`.

## Value and default

| | |
|---|---|
| Value | Text: the prop's name without `PROP_` (`Lantern` for `PROP_Lantern`) |
| Default | Not there: nothing appears |

## What it becomes in the game

The component [`PropSpawn { prop }`](../reference.md#propspawn) on the object's entity.
`Scenes::load_level` loads the prop's file along with the level, and spawning the level
spawns the prop as the entity's child, with an
[`AnimationPlayer`](../reference.md#animationplayer) if the prop has animations.
Despawning the entity removes the prop. See
[Markers and templates](../features/markers-and-templates.md) and
[Behaviour from custom properties](../features/custom-properties.md).

## Example

In Blender, on the empty `LanternPost`:

```text
PropSpawn = Lantern
```

In Rust, finding what was placed (from `examples/hopper`):

```rust
gems: Query<(&GlobalTransform, &Properties), With<PropSpawn>>,
```

## Shown by

- [`scene`](../examples/scene.md): two lanterns and a flag appear on three empties.
- [`hopper`](../examples/hopper.md): `PropSpawn` = `Gem` on five empties, which also carry
  the game's own `Pickup` property.
- [`rally`](../examples/rally.md): 89 empties place the posts, the trees and the sign
  around the circuit.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): the same
  lanterns, flag and gems, loaded and unloaded with their levels.

## Used in

Every example in which `"PropSpawn"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `"PropSpawn"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](../examples/hopper.md) | `"PropSpawn"` in `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](../examples/levels.md) | `"PropSpawn"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`rally`](../examples/rally.md) | `"PropSpawn"` in `examples/rally/assets/levels/LVL_Circuit.glb` |  |
| [`scene`](../examples/scene.md) | `"PropSpawn"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

## Limits and messages

- Console status: `examples/scene` and `examples/rally` have passed their checks on a
  real PlayStation 2.
- The value must be text, and `PropSpawn` = `Lantern` needs
  `assets/props/PROP_Lantern.glb`: the value is the name without the prefix.
- The name is spelt exactly: `Propspawn` is not `PropSpawn`.
- All copies share the prop's meshes and textures.
- The converter prints nothing for it.
- The guide: [Behaviour: custom properties](../BLENDER.md#behaviour-custom-properties).
  To place props from code instead, see [Templates](../levels.md#templates).
