# `aim-targets`

Category: [Examples](README.md) › Hits and aiming

## What it shows

Aim assist by property: a small range made by a script the way Blender would export it.
Objects with the `AimTarget` property are targets, a decoy without it is never helped, a
higher priority wins over a target nearer the middle, and the camera keeps its target
while the view shakes. The properties `Points` and `Team` become the game's own
components.

## Picture

No picture: it draws nothing a picture could be taken of, or it is a program for the
console only.

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc aim-targets --run` |
| In a browser | `./x web aim-targets --run` |
| On a console | `./x ps2 aim-targets --release --run` |
| Its checks | `./x pc aim-targets --test`, `./x web aim-targets --test`, `./x ps2 aim-targets --release --test` |

## Controls

Right stick: turn the view. In a test and on a console a recording plays the first seconds.

## What it checks

11 checks (`./x pc aim-targets --test`); the program prints each with `ok` or `FAIL`:

- the objects with the AimTarget property, and only they, are targets
- a property's value is the component's: priority 3, a switch 1, aim 1.6 m up
- the game's own properties became its components: Points from a number, Team from text
- an object without AimTarget is never helped (as a target it would be)
- a higher priority wins over a target nearer the middle
- and draws the view across to itself, never past it
- with stickiness the help stays on one of two equal targets while the view shakes
- without it the help flips between them every frame
- removing AimTarget at run time stops the help, inserting it again restores it
- removing AimAssist sets the camera's help to none; another aiming entity goes on
- something was drawn

## Uses

| Feature or property | Where in this example |
|---|---|
| [Aim assist](../features/aim-assist.md) | `Assist` at `src/lib.rs` line 55; `AssistPrefer` at line 60 |
| [Aim assist by property](../features/aim-targets.md) | `AimTarget` at `src/lib.rs` line 145; `AimAssist` at line 190; `AimFrom` at line 201; `AimHelp` at line 143; `Assist` at line 55 |
| [Assets by name](../features/assets.md) | the file `assets/levels/LVL_Range.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 151 |
| [Behaviour from custom properties](../features/custom-properties.md) | `Properties` at `src/lib.rs` line 70; `Value` at line 70 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 258 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 259 |
| [3D meshes, a camera and a light](../features/meshes.md) | `Mesh3d` at `src/lib.rs` line 355; `Camera3d` at line 184 |
| [Properties that become components](../features/properties-as-components.md) | `FromProperty` at `src/lib.rs` line 69; `Value` at line 70 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 221 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 171; `SceneId` at line 136 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 427 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 213 |
| [`AimHeight`](../properties/AimHeight.md) (property) | `"AimHeight"` at `make-assets.py` line 31 |
| [`AimTarget`](../properties/AimTarget.md) (property) | `"AimTarget"` at `make-assets.py` line 31 |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Range.glb` |
| [Your own properties](../properties/your-own.md) (property) | `.property` at `src/lib.rs` line 153; `.property_with` at line 155; `Properties` at line 70 |
- **Engine types:** [`AimAssist`](../reference.md#aimassist),
  [`AimFrom`](../reference.md#aimfrom), [`AimHelp`](../reference.md#aimhelp),
  [`AimTarget`](../reference.md#aimtarget), [`Assist`](../reference.md#assist),
  [`AssistPrefer`](../reference.md#assistprefer), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`FromProperty`](../reference.md#fromproperty), [`Mesh3d`](../reference.md#mesh3d),
  [`Meshes`](../reference.md#meshes), [`Properties`](../reference.md#properties),
  [`PropertyApp`](../reference.md#propertyapp), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Text`](../reference.md#text), [`Value`](../reference.md#value). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/aim-targets/assets/`, made by `make-assets.py` (run it
  again to change them). The build converts them ([Assets and file names](../assets.md)).

## Console status

Not run on a console yet.

## Files

`examples/aim-targets/src/lib.rs`, `examples/aim-targets/make-assets.py`.

## See also

- Guide: [Your own properties as
  components](../BLENDER.md#your-own-properties-as-components), [Aim assist by
  property](../collision.md#aim-assist-by-property)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
