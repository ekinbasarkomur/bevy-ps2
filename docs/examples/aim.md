# `aim`

Category: [Examples](README.md) › Hits and aiming

## What it shows

Aim assist and nothing else: a view turned with the right stick and five targets round it,
one of them behind a wall. The target that helps turns orange, and the turn and the
stick's slow-down are on screen.

## Picture

![The example aim on screen](../images/examples/aim.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc aim --run` |
| In a browser | `./x web aim --run` |
| On a console | `./x ps2 aim --release --run` |
| Its checks | `./x pc aim --test`, `./x web aim --test`, `./x ps2 aim --release --test` |

## Controls

Right stick: turn the view. Cross: assist on or off. Square: the target nearest the
middle, or the nearest in metres. In a test and on a console a recording plays the first
seconds.

## What it checks

10 checks (`./x pc aim --test`); the program prints each with `ok` or `FAIL`:

- the recording pressed the four buttons
- outside the cone nothing moves
- inside the cone the near target pulls and slows the stick
- the pull closes every frame and never passes
- the target behind the wall never pulls
- Centre takes the target nearest the middle, Nearest the nearest in metres
- each keeps its own target, and Nearest draws the view across to the one beside
- with the assist off nothing moves
- the wall is between the eye and the walled target
- something was drawn

## Uses

- **Features:** [Aim assist](../features/aim-assist.md)
- **Properties:** none: it reads no custom property from Blender.
- **Engine types:** [`Assist`](../reference.md#assist),
  [`AssistHelp`](../reference.md#assisthelp),
  [`AssistPrefer`](../reference.md#assistprefer), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Collision`](../reference.md#collision),
  [`Color`](../reference.md#color), [`Controllers`](../reference.md#controllers),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Mesh`](../reference.md#mesh), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Port`](../reference.md#port),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`Quad`](../reference.md#quad),
  [`Recording`](../reference.md#recording), [`Text`](../reference.md#text). Crates under
  them: `ps2-rt`.
- **Assets:** none: everything is made in code.

## Console status

Not run on a console yet.

## Files

`examples/aim/src/lib.rs`.

## See also

- Guide: [Aim assist](../collision.md#aim-assist)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
