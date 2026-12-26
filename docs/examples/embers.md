# `embers`

Category: [Examples](README.md) › Effects and lighting

## What it shows

Particles from the engine's `Emitter`: a fountain, a burst on demand and a one-shot, with
and without a picture, in 2D and in 3D behind and in front of a wall and a pane of glass.
In a test it also prints what 200, 500 and 1000 particles cost.

## Picture

![The example embers on screen](../images/examples/embers.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc embers --run` |
| In a browser | `./x web embers --run` |
| On a console | `./x ps2 embers --release --run` |
| Its checks | `./x pc embers --test`, `./x web embers --test`, `./x ps2 embers --release --test` |

## Controls

Left stick or d-pad: move the fountain. Cross: a burst. In a test and on a console a
script plays the first seconds.

## What it checks

34 checks in a run on a PC (`./x pc embers --test`); the program prints each with `ok` or
`FAIL`:

- 100 a second, two a frame: 18 sparks after 9 frames of time
- the one-shot burst is all there at once
- the fire, 60 a second: 10 whole ones after 9 frames of time
- nothing comes from an emitter with no rate until it is asked
- a burst on demand: 40 at once
- every particle alive was sent to the graphics chip
- 78 sparks after 39 frames of time
- the one-shot emitter has removed itself
- an emitter asked for more than it holds keeps to what it holds
- the background
- a particle is added to what is behind it
- two on one spot are twice as bright
- a particle with a picture adds its picture
- and nothing where the picture is empty
- with Blend::Over a particle is mixed the ordinary way
- the wall
- a particle behind the wall is not drawn
- a particle in front of the wall is added to it
- a particle in the open is added to the background
- its size on screen is its size in the world seen from that far: inside
- and just outside, to the side
- and just outside, below
- the glass
- a particle behind the glass is seen through it
- a particle in front of the glass is added on top of it
- the picture is the software model's reference
- the fountain holds at 100: as many die as are born
- the burst has burnt out
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn
- all of an emitter's particles are alive and drawn

The source has 11 `.check(` calls: some run more than once, or only on some platforms.

## Uses

- **Features:** [Blend modes: glow and shade](../features/blend-modes.md), [Particles](../features/particles.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`AlphaMode`](../reference.md#alphamode),
  [`Blend`](../reference.md#blend), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`Emitter`](../reference.md#emitter),
  [`FrameStats`](../reference.md#framestats), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`MeshId`](../reference.md#meshid),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`Spread`](../reference.md#spread), [`SpriteSheet`](../reference.md#spritesheet),
  [`Text`](../reference.md#text). Crates under them: `ps2-rt`, `ps2-gs`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/embers/src/lib.rs`.

## See also

- Guide: [Particles](../effects.md#particles)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
