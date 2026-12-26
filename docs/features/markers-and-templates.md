# Markers and templates

Category: [Features](README.md) › Levels and worlds

## What it is

A level says where things are; the game decides what they are. A marker is an object
with a name, usually an empty, that the game asks for by that name. A template is a
prop made once, of which the game spawns one more copy at every marker: an enemy, a
pickup.

## Turn it on

Nothing to switch on: name the objects in Blender and ask
[`Scenes`](../reference.md#scenes) for them. Names are looked up in a sorted list made
when the scene was loaded, so no entity is searched.

## Smallest example

```rust
fn enter_level(mut commands: Commands, levels: Res<Levels>, mut scenes: ResMut<Scenes>,
               mut display: ResMut<Display>, mut meshes: ResMut<Meshes>) {
    let (Some(level), Some(root)) = (levels.scene(), levels.root()) else { return };
    let places: Vec<Transform> = scenes.markers(level, "Bat").map(|(_, at)| at).collect();
    for at in places {
        let bat = scenes
            .spawn_prop("Bat", at, &mut commands, &mut display, &mut meshes)
            .unwrap();
        // A child of the level's root: gone when the level goes.
        commands.entity(bat).insert((Enemy, ChildOf(root)));
    }
}
```

## Settings and defaults

| Call | Default | What it is |
|---|---|---|
| `scenes.marker(level, name)` | `None` | Where that object is, read from the file |
| `scenes.markers(level, prefix)` | | Every object whose name starts so, in the order of the names |
| `scenes.entity_named(player, name)` | `None` | The entity spawned for an object |
| `scenes.spawn_prop(name, at, ..)` | | One more copy of `PROP_<name>` at a place |
| `scenes.load_prop(name, ..)` | | Loads a prop before it is needed, to stay for the whole game |
| `levels.switch_to(..).with_prop(name)` | | Loads a prop with the level, so the first copy does not stop the game |

## Blender properties

- [Marker names](../properties/marker-names.md): `Bat`, `Bat.001`, `Bat.002`.
- [`PROP_<Name>` collections](../properties/PROP.md): the template itself.
- [`PropSpawn`](../properties/PropSpawn.md): the level says which prop appears where,
  with no code.

## Example program

- [`levels`](../examples/levels.md): one copy of a prop at every object whose name
  starts with the level's marker name.
- [`gleamway`](../examples/gleamway.md): each level's goal found by the marker `Goal`.

## Used in

Every example in which `.marker`, `.markers` or `.spawn_prop` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`auto-lod`](../examples/auto-lod.md) | `.spawn_prop` at `examples/auto-lod/src/lib.rs` line 123 |  |
| [`extras`](../examples/extras.md) | `.spawn_prop` at `examples/extras/src/lib.rs` line 286 |  |
| [`gleamway`](../examples/gleamway.md) | `.marker` at `examples/gleamway/src/demo.rs` line 605 |  |
| [`levels`](../examples/levels.md) | `.marker` at `examples/levels/src/lib.rs` line 594; `.markers` at line 348; `.spawn_prop` at line 354 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- Every copy draws from the same meshes and textures: a hundred bats take the memory
  of one plus a hundred sets of entities.
- The first `spawn_prop` of a prop that is not loaded reads its file, which stops the
  game for a moment.
- `markers` matches the start of a name: `"Bat"` also finds `Battery`. End a family's
  name with a dot (`"Bat."`) if that can happen.
- A name is at most 255 bytes, and compared exactly, capitals included.

## Guide and reference

- Guide: [Levels and loading: 5. Markers and templates from Blender](../levels.md#5-markers-and-templates-from-blender),
  [From Blender to the PS2: Markers and templates](../BLENDER.md#markers-and-templates)
- Reference: [`Scenes`](../reference.md#scenes), [`Levels`](../reference.md#levels),
  [`PropSpawn`](../reference.md#propspawn)
- Related features: [Spawn points](spawn-points.md),
  [Switching and unloading levels](levels.md), [Scenes from Blender](scenes-from-blender.md)
