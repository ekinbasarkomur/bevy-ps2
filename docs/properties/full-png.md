# `<picture>.full.png` file names

Category: [Properties](README.md) › Naming conventions

## What it does

A picture whose file name ends in `.full.png` keeps all its colours. Every other
picture in `assets/` is reduced to 255 colours so that it can be stored as a palette
texture, which takes a quarter of the video memory.

## Where to put it in Blender

Nowhere in Blender: it is the name of a **picture file** in the game's `assets/`
folder. Rename `title.png` to `title.full.png`. (Textures inside a `.glb` are always
reduced to 256 colours.)

## Value and default

| | |
|---|---|
| Value | `.full` just before the extension: `title.full.png` (capitals do not matter; `.jpg`, `.jpeg` and `.bmp` work the same way) |
| Default | Without it: at most 255 colours, a palette picture |

## What it becomes in the game

A `.qoi` file with the `.full` taken out of its name: `title.full.png` is loaded as
`"title.qoi"`. See [Assets by name](../features/assets.md) and
[Sprites](../features/sprites.md).

## Example

In the game's folder:

```text
assets/title.full.png
```

In Rust:

```rust
let title = display.load_image_asset("title.qoi").expect("title.qoi is missing");
```

## Shown by

No example shows this yet. [`gleamway`](../examples/gleamway.md) has ordinary `.png`
pictures in its `assets/` (`panel.png`, `gate.png`), which become palette pictures.

## Used in

Every example in which `file:.full.png` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`fullcolour`](../examples/fullcolour.md) | the file `examples/fullcolour/assets/gradient.full.png` |  |

## Limits and messages

- For each picture the build prints one line that says which kind it made:
  `assets: title.full.png -> title.qoi (256x256, all colours)`; an ordinary picture ends
  in `palette)`.
- A full-colour picture takes four times the video memory of a palette one. All
  textures together get about 0.9 MB in a 3D game.
- Pictures can be any size up to 512x512.
- `title.png` and `title.full.png` in one folder would both become `title.qoi`: keep
  one.
- The guide:
  [Assets: what goes in, what comes out](../assets.md#what-goes-in-what-comes-out).
