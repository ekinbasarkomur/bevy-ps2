# `mixes`

Category: [Examples](README.md) › Effects and lighting

## What it shows

The three ways something can be mixed with what is behind it: over it, added to it, taken
away from it. Rectangles, sprites and meshes in each mode, every one checked against the
graphics chip's blend formula.

## Picture

![The example mixes on screen](../images/examples/mixes.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc mixes --run` |
| In a browser | `./x web mixes --run` |
| On a console | `./x ps2 mixes --release --run` |
| Its checks | `./x pc mixes --test`, `./x web mixes --test`, `./x ps2 mixes --release --test` |

## Controls

None: it runs by itself.

## What it checks

41 checks in a run on a PC (`./x pc mixes --test`); the program prints each with `ok` or
`FAIL`:

- everything is there
- a rectangle is added to the strip
- two rectangles are added one after the other
- a rectangle is taken away from the strip
- a rectangle with Blend::Over is solid
- the strip itself is untouched between them
- a sprite as always
- a sprite, added
- a sprite, taken away
- a sprite, added at half strength
- a plain sprite drawn after those is as always
- a rectangle is added to the strip
- two rectangles are added one after the other
- a rectangle is taken away from the strip
- a rectangle with Blend::Over is solid
- the strip itself is untouched between them
- a sprite as always
- a sprite, added
- a sprite, taken away
- a sprite, added at half strength
- a plain sprite drawn after those is as always
- the first sprite after the 3D glows is mixed as always
- adding stops at full brightness
- taking away stops at black
- the wall
- a glow is added to the wall behind it
- a glow at half strength adds half
- shade is taken away from the wall
- a textured glow adds its picture
- less where the picture is half see-through
- up to white and no further
- and nothing where the picture is empty
- ordinary glass drawn after the glows is mixed as always
- a solid block in front of a glow hides it
- a glow behind the wall does not show
- a glow over the background
- two glows that cross both show: a glow does not write depth
- a glow cut at the edge of the view (on the CPU) is added too
- the strip of floor was cut on the CPU, the rest went to the vector unit
- the picture is the software model's reference
- the next frames are the same picture: nothing is left switched over

The source has 10 `.check(` calls: some run more than once, or only on some platforms.

## Uses

| Feature or property | Where in this example |
|---|---|
| [Baked light](../features/baked-light.md) | `.unlit` at `src/lib.rs` line 112 |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 81 |
| [Blend modes: glow and shade](../features/blend-modes.md) | `Blend` at `src/lib.rs` line 166; `AlphaMode` at line 246 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 319 |
| [Materials](../features/materials.md) | `AlphaMode` at `src/lib.rs` line 246; `.textured` at line 241; `.unlit` at line 112 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 110; `Camera3d` at line 215 |
| [Rectangles](../features/quads.md) | `Quad` at `src/lib.rs` line 152 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 74 |
| [Sprites](../features/sprites.md) | `Sprite` at `src/lib.rs` line 191 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 209 |
- **Engine types:** [`AlphaMode`](../reference.md#alphamode),
  [`Blend`](../reference.md#blend), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`MeshId`](../reference.md#meshid), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Sprite`](../reference.md#sprite), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/mixes/src/lib.rs`.

## See also

- Guide: [Glow: additive and subtractive
  blending](../effects.md#glow-additive-and-subtractive-blending)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
