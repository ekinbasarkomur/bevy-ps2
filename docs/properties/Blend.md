# `Blend`

Category: [Properties](README.md) › Rendering and materials

## What it does

The object is added to what is behind it (a glow: a flame, a lamp's halo, a beam of
light) or taken away from it (shade, dark smoke), instead of covering it.

## Where to put it in Blender

On a **mesh object**: Object tab → Custom Properties → New, then the gear: name it
`Blend`, set its type to **String**. Give the object's material an **Emission** shader
as well, so that it shows its own colour whatever the game's lights do.

## Value and default

| | |
|---|---|
| Value | The text `add` or `subtract` (capitals do not matter) |
| Default | Not there, or any other value: the object is drawn as usual |

## What it becomes in the game

The component [`Blend::Add`](../reference.md#blend) or `Blend::Subtract` on every drawn
part of the object (each of its materials). See
[Blend modes: glow and shade](../features/blend-modes.md) and
[Materials](../features/materials.md).

## Example

In Blender, on the object `Lantern`:

```text
Blend = add
```

In Rust, the same thing for a mesh spawned in code:

```rust
commands.spawn((unlit(strip, FLOOR), Blend::Add, Transform::default()));
```

## Shown by

No example shows this yet. [`mixes`](../examples/mixes.md) puts `Blend::Add` and
`Blend::Subtract` on meshes, sprites and rectangles in code and checks the colours that
come out.

## Used in

Every example in which `"Blend"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

**None.** No example's code or assets have it.

## Limits and messages

- Console status: built for the console, not run on one yet. The rule from Blender is
  checked by a unit test of the scene reader, not yet by an exported `.blend`.
- The value must be text: `Blend` = 1 does nothing.
- Black adds nothing, so a glow needs no alpha: paint it bright in the middle and black
  at the rim. The colour's alpha still scales how much is added.
- The object is see-through to the engine whatever its material says: drawn after the
  solid things, hidden by what is in front of it, and hiding nothing.
- Several materials on the object all glow: split the object if only a part should.
- Blender's viewport shows the object as an ordinary solid one.
- The converter prints nothing for it.
- The guides: [Glows](../BLENDER.md#glows) and
  [Effects: from Blender](../effects.md#3-from-blender).
