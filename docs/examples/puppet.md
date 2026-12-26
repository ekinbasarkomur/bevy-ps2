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

- **Features:** [Animations from Blender](../features/animations.md), [Bones and skins](../features/bones.md), [Vector maths on VU0](../features/vu0-maths.md)
- **Properties:** [`CH_<Name>` collections](../properties/CH.md), [`LVL_<Name>` collections](../properties/LVL.md), [Animation names: the names of NLA tracks](../properties/animation-names.md), [Bone names](../properties/bone-names.md)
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
