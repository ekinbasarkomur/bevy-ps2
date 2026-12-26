# `lantern`

Category: [Examples](README.md) › Effects and lighting

## What it shows

A night walk made in code: a picture as the sky that slides as the camera turns, a shadow
that is cut off at a ledge and goes down stairs in pieces, and a lantern that lights the
crate beside it.

## Picture

![The example lantern on screen](../images/examples/lantern.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc lantern --run` |
| In a browser | `./x web lantern --run` |
| On a console | `./x ps2 lantern --release --run` |
| Its checks | `./x pc lantern --test`, `./x web lantern --test`, `./x ps2 lantern --release --test` |

## Controls

None: it runs by itself.

## What it checks

24 checks (`./x pc lantern --test`); the program prints each with `ok` or `FAIL`:

- the level is drawn
- a 256x64 picture with a palette takes 17 KB of video memory
- the samples cover hills and clear sky
- every solid texel is on screen exactly, two pixels to a texel
- the middle of the picture is in the middle of the screen
- between the stars the sky's own colours show through
- above the strip there is only the sky
- turning the camera slides the picture by whole pixels
- and that is a different part of the picture
- a fifth of a turn on, the picture has come round
- the ball is over the platform
- its shadow lies on the platform
- nothing of it hangs in the air past the ledge
- and the floor far below gets none
- the lantern brightens the crate near it
- with its own warm colour
- the crate out of its range is as it was
- a side that faces the lantern less gets less of it
- the baked floor beside the lantern takes no light from it
- the ball is on the top tread
- its shadow lies on the top tread
- and on the next tread down, as a piece of its own
- the tread beyond its rim is as it was
- the platform is as it was now that the ball has left it

## Uses

- **Features:** [Baked light](../features/baked-light.md), [Blob shadows](../features/blob-shadows.md), [Coloured lights for what moves](../features/coloured-lights.md), [Point lights](../features/point-lights.md), [A sky](../features/sky.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Ambient`](../reference.md#ambient),
  [`BlobShadow`](../reference.md#blobshadow), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Display`](../reference.md#display),
  [`FrameStats`](../reference.md#framestats), [`Image`](../reference.md#image),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`PointLight`](../reference.md#pointlight),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Sky`](../reference.md#sky),
  [`SkyPicture`](../reference.md#skypicture), [`Sun`](../reference.md#sun),
  [`Text`](../reference.md#text), [`View`](../reference.md#view). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/lantern/src/lib.rs`.

## See also

- Guide: [A picture as the sky](../lighting.md#a-picture-as-the-sky)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
