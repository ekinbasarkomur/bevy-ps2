# `puppet`

Category: [Examples](README.md) › Animation

## What it shows

A character on bones: a lantern fish bent by a five-bone armature from Blender, with three
animations to switch between, faster, slower, backwards and paused.

## Picture

![The example puppet on screen](../images/examples/puppet.png)

## Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc puppet --run` |
| In a browser | `./x web puppet --run` |
| On a console | `./x ps2 puppet --release --run` |
| Its checks | `./x pc puppet --test`, `./x web puppet --test`, `./x ps2 puppet --release --test` |

## Controls

D-pad left and right: the previous and the next animation. D-pad up and down: faster and
slower; down past zero plays backwards. Cross: pause and resume. Left stick: turn the
fish. In a test and on a console a script plays the first seconds.

## What it checks

10 checks (`./x pc puppet --test`); the program prints each with `ok` or `FAIL`:

- the fish's mesh hangs on five bones
- every bone is an entity with its name from Blender
- three animations with their names and lengths
- the script played all three
- swimming bends the mesh further than idling
- rolling turns the whole fish about its spine
- speed 0 holds the pose
- and it moves on afterwards
- the fish is drawn
- the fish is in the picture

## Uses

| Feature or property | Where in this example |
|---|---|
| [Animations from Blender](../features/animations.md) | `AnimationPlayer` at `src/lib.rs` line 137; `.animation` at line 181 |
| [Assets by name](../features/assets.md) | the file `assets/characters/CH_Lumen.glb` |
| [Bevy's App and ECS on the console](../features/bevy-app.md) | `Ps2Plugin` at `src/lib.rs` line 88 |
| [Bones and skins](../features/bones.md) | `Skin` at `src/lib.rs` line 196 |
| [Frame counters](../features/frame-counters.md) | `FrameStats` at `src/lib.rs` line 132 |
| [The controller](../features/gamepad.md) | `Gamepad` at `src/lib.rs` line 135; `GamepadButton` at line 154 |
| [Recorded input and games that play by themselves](../features/recorded-input.md) | `self_play` at `src/lib.rs` line 144 |
| [Scenes from Blender](../features/scenes-from-blender.md) | `Scenes` at `src/lib.rs` line 98; `SceneId` at line 55 |
| [Checks that run the same everywhere](../features/self-checks.md) | `Checks` at `src/lib.rs` line 258 |
| [Text](../features/text.md) | `Text` at `src/lib.rs` line 120 |
| [`CH_<Name>` collections](../properties/CH.md) (property) | the file `assets/characters/CH_Lumen.glb` |
| [`LVL_<Name>` collections](../properties/LVL.md) (property) | the file `assets/levels/LVL_Tank.glb` |
| [Animation names: the names of NLA tracks](../properties/animation-names.md) (property) | `.animation` at `src/lib.rs` line 181 |
- **Engine types:** [`AnimationPlayer`](../reference.md#animationplayer),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`Meshes`](../reference.md#meshes), [`Ps2Plugin`](../reference.md#ps2plugin),
  [`SceneId`](../reference.md#sceneid), [`Scenes`](../reference.md#scenes),
  [`Skin`](../reference.md#skin), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/puppet/assets/`, exported from `art/Lumen.blend` ([From
  Blender to the PS2](../BLENDER.md)). The build converts them ([Assets and file
  names](../assets.md)).

## Console status

Passed on a real PlayStation 2.

## Files

`examples/puppet/src/lib.rs`; `assets/` holds the fish and its tank; `art/Lumen.blend` is
the source.

## See also

- Guide: [Bones](../BLENDER.md#bones)
- [The examples' gallery](../gallery.md) runs it in a web page, with its code beside it.
