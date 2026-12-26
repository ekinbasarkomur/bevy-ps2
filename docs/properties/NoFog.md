# `NoFog`

Category: [Properties](README.md) › Rendering and materials

## What it does

The game's fog leaves the object alone: it keeps its own colour at any distance. For a
beacon, a far light or a sign that must stay readable.

## Where to put it in Blender

On a **mesh object** of a level, prop or character collection: Object tab → Custom
Properties → New. A property on a collection, a mesh or a material is not carried over.

## Value and default

| | |
|---|---|
| Value | Anything: the engine only looks at whether the property is there (`NoFog` = 0 is still on; remove the property to switch it off) |
| Default | Not there: the object is fogged like the rest |

## What it becomes in the game

The component [`NoFog`](../reference.md#nofog) on each drawn part of the object. It does
something only in a game that has a [`Fog`](../reference.md#fog) resource
([Fog by distance](../features/fog.md)).

## Example

In Blender, on the object `Beacon`:

```text
NoFog = 1
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((beacon, NoFog, Transform::from_translation(BEACON)));
```

## Shown by

No example shows this yet. [`mist`](../examples/mist.md) puts the
`NoFog` component on a mesh in code and checks that it keeps its colour.

## Used in

Every example in which `"NoFog"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

**None.** No example's code or assets have it.

## Limits and messages

- The converter prints nothing for it: the property travels as a plain number or text.
- The exporter must have **Include → Custom Properties** on, or it does not arrive.
