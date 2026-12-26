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

| Feature or property | Where in this example |
|---|---|
| [Animations from Blender](../features/animations.md) | `AnimationPlayer` at `src/lib.rs` line 350; `.animation` at line 469 |
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Climber.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 159 |
| [Climbing](../features/climbing.md) | `Climb` at `src/lib.rs` line 114; `ClimbInput` at line 279; `ClimbRules` at line 103; `ClimbState` at line 296 |
| [Feet on the ground](../features/foot-ik.md) | `Leg` at `src/lib.rs` line 231 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 341 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 278; `GamepadButton` at line 332 |
| [Grab points and vaulting](../features/grab-points.md) | `Ledges` at `src/lib.rs` line 102; `vault_check` at line 361; `Grab` at line 285; `LedgeRules` at line 213 |
| [Hands on points](../features/hand-ik.md) | `HandIk` at `src/lib.rs` line 230; `Leg` at line 231 |
| [Level collision from Blender](../features/level-collision.md) | `Collision` at `src/lib.rs` line 101; `.ground` at line 504 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 203; `Camera3d` at line 245 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 280 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 196; `SceneId` at line 104 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 596 |
| [Sweeps: things that move](../features/sweeps.md) | `.sweep_capsule` at `src/lib.rs` line 494; `.nearest` at line 460 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 255 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Climber.glb` |
| [Animation names: the names of NLA tracks](../properties/animation-names.md) (property) | `.animation` at `src/lib.rs` line 469 |
| [Bone names](../properties/bone-names.md) (property) | `.entity_named` at `src/lib.rs` line 544 |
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
