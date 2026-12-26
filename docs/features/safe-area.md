# Anchors and the TV's safe area

Category: [Features](README.md) › UI and text

## What it is

A TV with a picture tube hides the outermost part of the picture, and a PAL picture is
taller than an NTSC one. An `Anchor` says where a thing belongs (a corner, an edge, the
centre) and the engine puts it there every frame, inside the safe area, on both.

## Turn it on

Add [`UiPlugin`](../reference.md#uiplugin) beside `Ps2Plugin`, then put an
[`Anchor`](../reference.md#anchor) on an entity without a parent. The plugin adds the
[`SafeArea`](../reference.md#safearea) resource.

## Smallest example

```rust
// The score: its top right corner in the top right corner of the safe area.
commands.spawn((
    Text::new("0", 2, WHITE),
    TextStyle { align: Align::Right, valign: VAlign::Top, ..Default::default() },
    Anchor::TOP_RIGHT,
));

fn widen(mut safe: ResMut<SafeArea>) {
    *safe = SafeArea { x: 48.0, y: 36.0 };
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `Anchor::TOP_LEFT`, `TOP`, `TOP_RIGHT`, `LEFT`, `CENTRE`, `RIGHT`, `BOTTOM_LEFT`, `BOTTOM`, `BOTTOM_RIGHT` | | The nine places; or `Anchor::new(Align, VAlign)` |
| `.offset(x, y)` | (0, 0) | Pixels from there, +x right and +y up |
| `.edge()` | inside the safe area | Measures from the real edge of the picture: for a background |
| `SafeArea { x, y }` | 32 and 24 | Pixels kept clear at the left and right, and at the top and bottom |

## Blender properties

None: this is set in code.

## Example program

- [`screens`](../examples/screens.md): a HUD in three corners with no coordinates
  worked out by hand, on PAL and NTSC alike.
- [`gleamway`](../examples/gleamway.md): the HUD and the menus of a whole game.

## Used in

Every example in which `Anchor` or `SafeArea` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`gleamway`](../examples/gleamway.md) | `Anchor` at `examples/gleamway/src/lib.rs` line 435; `SafeArea` at `examples/gleamway/src/demo.rs` line 340 |  |
| [`screens`](../examples/screens.md) | `Anchor` at `examples/screens/src/lib.rs` line 373; `SafeArea` at line 895 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A few instructions per anchored entity per frame (an estimate, not measured).
- The entity's edge is lined up, not its middle, for a quad, sprite, panel, bar or
  text. Anything else (a `Menu`, an empty parent) is a point.
- The plugin sets the `Transform`'s x and y and leaves z to the game. An anchored
  entity ignores the 2D camera.
- An `Anchor` on a child entity is not supported.
- Nothing is clipped to the safe area: it only says where anchors are.
- 64 and 48 is the cautious choice for text that must be read on every set.

## Guide and reference

- Guide: [Menus, HUDs and screens: 3. Corners, edges and the safe area](../ui.md#3-corners-edges-and-the-safe-area)
- Reference: [`Anchor`](../reference.md#anchor), [`SafeArea`](../reference.md#safearea),
  [`UiPlugin`](../reference.md#uiplugin)
- Related features: [Panels, bars and icons](panels-and-bars.md), [Menus](menus.md),
  [Display options: PAL, NTSC and 16:9](display-options.md), [Text](text.md)
