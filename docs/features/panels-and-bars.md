# Panels, bars and icons

Category: [Features](README.md) › UI and text

## What it is

The pieces of a HUD. A panel is a small picture stretched to any size without its
corners being stretched with it. A bar is a meter that fills from the left. An icon is
a sprite from a sheet, which needs nothing new.

## Turn it on

Add [`UiPlugin`](../reference.md#uiplugin) beside `Ps2Plugin`, then spawn a
[`NineSlice`](../reference.md#nineslice) or a [`Bar`](../reference.md#bar). Without
the plugin the components do nothing.

## Smallest example

```rust
let panel = display.load_image_asset("panel.qoi")?;
commands.spawn((
    // Corners of 4 texels; the panel is 300 by 120 pixels on screen.
    NineSlice::new(panel, 4, Vec2::new(300.0, 120.0)),
    Transform::from_xyz(0.0, -150.0, 5.0),
));

commands.spawn((
    Health,
    Bar::new(Vec2::new(140.0, 12.0), Color(220, 60, 70), Color(60, 20, 40)),   // fill, back
    Transform::from_xyz(-200.0, 200.0, 5.0),
));
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `NineSlice::new(texture, border, size)` | | `border`: texels from each side that are corner and edge; `size`: pixels on screen |
| `.scale(n)` | 1 | Screen pixels a texel of the corners and edges |
| `.region((left, top, right, bottom))` | `None` (all) | The picture's part of a larger texture |
| `tint`, `opacity` | | As for a sprite; the panel is redrawn when they change |
| `Bar::new(size, fill, back)` | | Size in pixels, the filled colour, the empty colour |
| `Bar::value` | 1.0 | 0 to 1. Write it only when it differs: a write redraws the bar |
| `Bar::back` | | `None` draws only the filled part |
| `sheet.sprite(n, size)` | | An icon: an ordinary sprite from a sheet |

## Blender properties

None: this is set in code.

## Example program

- [`screens`](../examples/screens.md): a panel with an icon and a health bar at the top
  left of a HUD.
- [`gleamway`](../examples/gleamway.md): the HUD of a whole game.

## Used in

Every example in which `NineSlice` or `Bar` is found (looked for by `tools/doc-page.py
index` in every example's code, asset scripts and asset files; the words looked for are
the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`display`](../examples/display.md) | `Bar` at `examples/display/src/lib.rs` line 55 |  |
| [`gleamway`](../examples/gleamway.md) | `NineSlice` at `examples/gleamway/src/demo.rs` line 350; `Bar` at line 352 |  |
| [`levels`](../examples/levels.md) | `Bar` at `examples/levels/src/lib.rs` line 104 |  |
| [`screens`](../examples/screens.md) | `NineSlice` at `examples/screens/src/lib.rs` line 177; `Bar` at line 491 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- A panel is nine child sprites and a bar two child quads. They sort by
  `translation.z` like everything else and count in `FrameStats::sprites` and `quads`.
- Both are centred on their entity. A panel smaller than two corners gets smaller
  corners.
- A bar is horizontal, fills in whole pixels, and has no frame of its own: put it on a
  panel as the panel's child, a little in front.
- A `NineSlice` cannot be filled part of the way.

## Guide and reference

- Guide: [Menus, HUDs and screens: 2. Panels, bars and icons](../ui.md#2-panels-bars-and-icons)
- Reference: [`NineSlice`](../reference.md#nineslice), [`Bar`](../reference.md#bar),
  [`UiPlugin`](../reference.md#uiplugin)
- Related features: [Anchors and the TV's safe area](safe-area.md),
  [Sprites](sprites.md), [Sprite sheets and animation](sprite-animation.md),
  [Rectangles](quads.md)
