# Hints in the 3D view

Numbers in a panel say little about a place. With **Hints in the 3D view** ticked
(Scene / Game tab; on by default) the add-on draws what the properties mean.

Example: the yard of [`examples/workflow`](../examples.md#workflow), from above, with
the guard, the spawner, the door and the ground selected.

![The yard with hints](../images/workflow/view-hints.png)

| Hint | For | Drawn |
|---|---|---|
| **A ring** on the ground | Each distance of a **selected** object: a field in metres (`Field::number(..).unit(Unit::Metres)`), `SpawnScatter`, `LodDistance`, each of `LodDistances`, `LodHide`, `DrawDistance`, and for a world of tiles `SpawnRadius` and `LoadRadius` | A circle of that radius around the object, with the property's name and value |
| **A cone** | An object that looks: `LineOfSight` or `LookFor`, with its `Range` and `Cone` (the usual 20 m and 60° to each side where they are not set) | A ring of the range, and a wedge of it as wide as the cone, the way the object faces |
| **A capsule or a box** | A hit area: `Hitbox` (the radius) with `HitLength`, or with `HitHalf` | The capsule's outline from the object along its +Y (the game's −z), turned and scaled with the object; with `HitHalf`, the box |
| **A line down** | `GroundProbe` (the reach) with `Lift` | From `Lift` above the object straight down by the reach, with a small cross at its end |
| **A line** | Each [reference to another object](field-object.md) of a **selected** object | A line to that object, labelled with the field's name |
| **A label** | Every **visible** object with a `Kind` or a `Spawner` | The kind's name, in the kind's colour (`KindInfo::color`) |

In the picture: the guard's three `Round` lines to its posts, the door's `Opens` line
to `Lamp.B`, the green ring of the spawner's `SpawnScatter` (2 m), and each object's
kind. `Gost` at the bottom left is the kind of an object whose `Kind` is misspelt:
the label shows what the file says.

Colours of rings: green for a spawner, blue for levels of detail, yellow for
distances, red for senses and hit areas, white for a game's own field.

The hints are drawn by the add-on over the view; they are not objects, are not
exported, and are not in a render. They are skipped in a Blender without a window.
At most 50 selected objects get rings and lines, and 300 visible ones a label.

## The shape and colour of an empty

A kind without a figure is an empty. `KindInfo` says how it looks:

```rust
// examples/workflow/src/kinds/crate_.rs
KindInfo::new(Self::NAME).about("A box with a weight and something in it")
    .group("Things").shape(KindShape::Cube, 0.4)
```

**Add → bevy-ps2 → Crate** makes an empty drawn as a cube of that size.
Shapes: `PlainAxes`, `Arrows`, `SingleArrow`, `Circle`, `Cube`, `Sphere`, `Cone`.
`.color(Color(..))` is the label's colour and the object's viewport colour.
`.group("Things")` is the heading the kind is under in the Add menu.

## Try changing

| Do | What happens |
|---|---|
| Set `SpawnScatter` on a selected spawner to 2 | One ring of 2 m, labelled "SpawnScatter 2 m" (the add-on's test asks for exactly this) |
| Select the guard | Lines to `Post.A` and `Post.B`, one for each name in `Round` |
| Untick **Hints in the 3D view** | All of it goes. The setting is for the session, not saved in the file |

Next: [The Scene / Game tab](addon-game.md)
