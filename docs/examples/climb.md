# `climb`

Category: [Examples](README.md) › Collision and movement

## What it shows

Climbing: a figure grabs a shelf, lets go, grabs it again, moves along it hand over hand,
reaches up to the top of the wall and pulls itself up. The body hangs on a spring and the
hands are held to the ledge.

## Picture

![The example climb on screen](../images/examples/climb.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc climb --run` |
| In a browser | `./x web climb --run` |
| On a console | `./x ps2 climb --release --run` |
| Its checks | `./x pc climb --test`, `./x web climb --test`, `./x ps2 climb --release --test` |

## Controls

Left stick or d-pad: walk; while hanging, move along the ledge. Cross: grab; while
hanging, pull up; with the stick up, reach for the ledge above. Square: let go. In a test
and on a console a script plays the first seconds.

## What it checks

9 checks (`./x pc climb --test`); the program prints each with `ok` or `FAIL`:

- it grabbed the shelf, let go, landed, and grabbed it again
- along the shelf it crossed from one ledge piece to the next
- it reached up to the top of the wall and pulled itself up
- the body never went past where its spring pulled it (1 mm)
- hanging still, the hands were on the ledge (1 cm)
- and the figure's hands were where the climb put them (3 cm)
- it ended standing on top of the wall
- walking, it never went into the level
- something was drawn

## Uses

- **Features:** [Climbing](../features/climbing.md), [Grab points and vaulting](../features/grab-points.md), [Hands on points](../features/hand-ik.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Bone names](../properties/bone-names.md), [Marker names: `<name>`, `<name>.001`, `<name>.002`](../properties/marker-names.md)
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`Camera3d`](../reference.md#camera3d), [`ClearColor`](../reference.md#clearcolor),
  [`Climb`](../reference.md#climb), [`ClimbInput`](../reference.md#climbinput),
  [`ClimbRules`](../reference.md#climbrules), [`ClimbState`](../reference.md#climbstate),
  [`Collision`](../reference.md#collision), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`HandIk`](../reference.md#handik), [`LedgeMove`](../reference.md#ledgemove),
  [`LedgeRules`](../reference.md#ledgerules), [`Ledges`](../reference.md#ledges),
  [`Leg`](../reference.md#leg), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/climb/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/climb/src/lib.rs`; `assets/characters/` holds the figure, made by
`make-assets.py`.

## See also

- Guide: [Climbing: the body on a spring](../collision.md#2e-climbing-the-body-on-a-spring)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
