# `Rotate`

Category: [Properties](README.md) › Level and spawning

## What it does

The object turns about its own up axis, all the time: a windmill's hub, a sign, a gem
that should catch the eye.

## Where to put it in Blender

On any **object** of a level, prop or character collection: Object tab → Custom
Properties → New. The axis is the object's own Z in Blender, which is up in the game.

## Value and default

| | |
|---|---|
| Value | A number: the speed in radians a second. Negative turns the other way |
| Default | Not there: no turning |

## What it becomes in the game

The component [`Rotate { speed }`](../reference.md#rotate) on the object's entity; the
engine turns it each frame. A game can put the same component on an entity of its own.
See [Behaviour from custom properties](../features/custom-properties.md).

## Example

In Blender, on the object `Sign`:

```text
Rotate = 1.5
```

In Rust, the same thing in code (from `examples/gallery`):

```rust
Rotate { speed: spin },
```

## Shown by

- [`scene`](../examples/scene.md): `Rotate` = 0.8 on the windmill's `Hub`; a check sees
  it turn.
- [`hopper`](../examples/hopper.md): 1.6 on the beacon's `Vane`, and 2.6 on the gem
  inside `PROP_Gem`, so every copy of the prop turns.
- [`rally`](../examples/rally.md): 1.5 on the `Sign`.
- [`levels`](../examples/levels.md) and [`gleamway`](../examples/gleamway.md): the same
  hub, vane and gems.

## Used in

Every example in which `"Rotate"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `"Rotate"` in `examples/gleamway/assets/levels/LVL_Hamlet.glb` |  |
| [`hopper`](../examples/hopper.md) | `"Rotate"` in `examples/hopper/assets/levels/LVL_Pond.glb` |  |
| [`levels`](../examples/levels.md) | `"Rotate"` in `examples/levels/assets/levels/LVL_Hamlet.glb` |  |
| [`rally`](../examples/rally.md) | `"Rotate"` in `examples/rally/assets/levels/LVL_Circuit.glb` |  |
| [`scene`](../examples/scene.md) | `"Rotate"` in `examples/scene/assets/levels/LVL_Hamlet.glb` |  |

## Limits and messages

- Console status: `examples/scene` and `examples/rally` have passed their checks on a
  real PlayStation 2.
- A text value does nothing: the engine wants a number.
- A property written as a small table with one entry counts as that entry's value:
  `Rotate` = `{"speed": 2}` is the same as `Rotate` = 2.
- The object's children turn with it.
- The converter prints nothing for it.
- The guide: [Behaviour: custom properties](../BLENDER.md#behaviour-custom-properties).
