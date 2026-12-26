# `bigvram`

Category: [Examples](README.md) › Measuring and diagnosing

## What it shows

More video memory than a PS2 has, on a PC and in a browser. With 8 MB it loads seventeen
textures, over 4 MB of them; with a PS2's 4 MB it loads three. Every texture is shown as a
tile and read back.

## Picture

![The example bigvram on screen](../images/examples/bigvram.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc bigvram --run` |
| In a browser | `./x web bigvram --run` |
| On a console | `./x ps2 bigvram --release --run` |
| Its checks | `./x pc bigvram --test`, `./x web bigvram --test`, `./x ps2 bigvram --release --test` |

## Controls

None: it runs by itself.

## What it checks

9 checks in a run on a PC (`./x pc bigvram --test`); the program prints each with `ok` or
`FAIL`:

- free video memory went down by the textures' size
- the textures alone are more than a PS2's video memory
- video memory is not taken from the game's RAM
- all tiles and the ball are drawn
- the first texture shows its colour
- every texture shows its own colour
- the last texture (a palette one, last in video memory) shows its colour
- a 3D mesh shows the last 32-bit texture
- background between the tiles

The source has 10 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 58 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 168 |
| [Materials](../features/materials.md) | `.textured` at `src/lib.rs` line 149 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 147; `Camera3d` at line 142 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 172 |
| [Sprites](../features/sprites.md) | `Sprite` at `src/lib.rs` line 136; `TextureId` at line 112 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 154 |
- **Engine types:** [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text),
  [`TextureId`](../reference.md#textureid). Crates under them: `ps2-rt`, `ps2-gs`,
  `ps2-image`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet. There it is the 4 MB case.

## Files

`examples/bigvram/src/lib.rs`.

## See also

- Guide: [More video memory than a PS2
  has](../PLATFORMS.md#more-video-memory-than-a-ps2-has-for-experiments)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
