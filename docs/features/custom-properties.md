# Behaviour from custom properties

Category: [Features](README.md) › Levels and worlds

## What it is

A custom property set on an object in Blender arrives on its entity in the game. The
engine understands some of them and gives the entity a component for each. All of
them, the engine's and your own, are also in the entity's `Properties` component, so a
game gives its own meaning to objects.

## Turn it on

Nothing in the game: the converter keeps every custom property of an object. In
Blender the exporter's **Include → Custom Properties** must be on. The engine's own
properties need no registering.

## Smallest example

```rust
fn doors(doors: Query<(&Properties, &GlobalTransform)>) {
    for (properties, at) in &doors {
        if let Some(target) = properties.text("LeadsTo") {
            // a door at `at.translation()` that leads to the level called `target`
        }
    }
}
```

## Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `properties.has(name)` | `false` | Whether the object has the property |
| `properties.number(name)` | `None` | The value as a number; a switch arrives as 1 or 0 |
| `properties.text(name)` | `None` | The value as text |
| `properties.get(name)` | `None` | The [`Value`](../reference.md#value), whatever its kind |
| `scenes.objects(level)` | | Every object's name, place and properties, without spawning anything |

## Blender properties

- [`SpawnPoint`](../properties/SpawnPoint.md): where the player starts.
- [`Rotate`](../properties/Rotate.md): the object turns about its own up axis.
- [`ColliderMarker`](../properties/ColliderMarker.md): collision that is not drawn.
- [`PropSpawn`](../properties/PropSpawn.md): a prop appears there as the object's child.
- [`Trigger`](../properties/Trigger.md), with [`Layers`](../properties/Layers.md) and
  [`Mask`](../properties/Mask.md): a trigger zone as large as the object.
- [`Blend`](../properties/Blend.md), [`ScrollU`](../properties/ScrollU.md),
  [`ScrollV`](../properties/ScrollV.md), [`NoFog`](../properties/NoFog.md): how the
  object is drawn.
- [Your own properties](../properties/your-own.md): any other name.

## Example program

- [`scene`](../examples/scene.md): `SpawnPoint`, `Rotate`, `PropSpawn` and
  `ColliderMarker` in one small level.
- [`hopper`](../examples/hopper.md): the engine's properties beside the game's own
  `Pickup` and `Goal`.
- [`rally`](../examples/rally.md), [`gallery`](../examples/gallery.md): the games' own
  `Waypoint` and `Stand`.

## Used in

Every example in which `Properties`, `Value`, `Rotate`, `ColliderMarker` or `PropSpawn` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | `Properties` at `examples/aim-targets/src/lib.rs` line 70; `Value` at line 70 |  |
| [`bumps`](../examples/bumps.md) | `Properties` at `examples/bumps/src/lib.rs` line 464; `Rotate` at line 340 |  |
| [`gallery`](../examples/gallery.md) | `Rotate` at `examples/gallery/src/lib.rs` line 156 |  |
| [`gleamway`](../examples/gleamway.md) | `Properties` at `examples/gleamway/src/world.rs` line 395 |  |
| [`hopper`](../examples/hopper.md) | `Properties` at `examples/hopper/src/lib.rs` line 211; `Rotate` at line 376; `PropSpawn` at line 211 |  |
| [`scene`](../examples/scene.md) | `Rotate` at `examples/scene/src/lib.rs` line 253; `ColliderMarker` at line 254; `PropSpawn` at line 156 |  |

## Cost and limits

- Console status: **run on a real PlayStation 2** for `SpawnPoint`, `Rotate`,
  `PropSpawn`, `ColliderMarker` and a game's own properties (`scene`, `hopper`,
  `rally`). `Trigger`, `Blend`, `ScrollU`, `ScrollV` and `NoFog` are built for the
  console, not run on one yet.
- Values are numbers, on/off switches (1 or 0) or text; at most 255 properties an object.
- Names are spelt exactly, capitals included.
- A property on a collection, a mesh or a material is not carried over.

## Guide and reference

- Guide: [From Blender to the PS2: Behaviour: custom properties](../BLENDER.md#behaviour-custom-properties),
  [Every property and name, in one table](../BLENDER.md#every-property-and-name-in-one-table)
- Reference: [`Properties`](../reference.md#properties), [`Value`](../reference.md#value),
  [`Rotate`](../reference.md#rotate), [`ColliderMarker`](../reference.md#collidermarker),
  [`PropSpawn`](../reference.md#propspawn)
- Related features: [Properties that become components](properties-as-components.md),
  [Spawn points](spawn-points.md), [Trigger zones](triggers.md)
