# Bones, skins and the `puppet` example

A character that bends at its joints has a skeleton inside it: bones made in Blender,
and a skin that follows them. This page covers bones and skins, the names of bones the
game can ask for, and the `puppet` example that plays a skinned fish.

## Bones and skins

A character that bends (an elbow, a fish's tail) is one mesh on a skeleton. In Blender
the skeleton is an **armature** and its pieces are **bones**; every corner of the mesh
follows one or two bones. In the game each bone is an entity, named as in Blender, that
animations move like any other object, and the mesh gets a
[`Skin`](../reference.md#skin): the component that bends the mesh to its bones once a
frame. Nothing about it is set up in code.

### Spawn a boned character

A boned character is loaded and spawned like any other scene. This is all
`examples/puppet` does for its fish:

From `examples/puppet/src/lib.rs`, lines 103-109:

```rust
    let fish = scenes.load("characters/CH_Lumen.scn", &mut display, &mut meshes);
    let (Ok(tank), Ok(fish)) = (tank, fish) else {
        panic!("could not load the tank or the fish: {tank:?} {fish:?}");
    };
    scenes.spawn(tank, &mut commands);
    let puppet = commands.spawn((Puppet, Transform::IDENTITY)).id();
    scenes.spawn_under(fish, puppet, &mut commands);
```

- `scenes.load` reads the converted file (`CH_Lumen.glb` in `assets/characters/`
  becomes `characters/CH_Lumen.scn` at build time).
- `commands.spawn((Puppet, Transform::IDENTITY))` makes the game's own entity for the
  fish: `Puppet` is a marker of this example, to find it again with a query.
- `scenes.spawn_under(fish, puppet, ..)` makes one entity for each object of the file
  as children of `puppet`: the five bones, each with Bevy's `Name` and a `Transform`,
  and the mesh with its `Skin`. `puppet` gets the `AnimationPlayer`.

Move, turn or scale `puppet` and the whole fish follows. Play an animation on its player
and the bones move; the first `Skin` of a game adds the job that bends meshes, which
runs late in the frame, once every bone has its place.

Two things can be read from a `Skin`, and the example's bottom line shows the first:

From `examples/puppet/src/lib.rs`, lines 216-217:

```rust
                skins.iter().next().map_or(0, Skin::bone_count),
                stats.triangles
```

| Member | What it is |
|---|---|
| `skin.bone_count()` | How many bones the mesh follows |
| `skin.bounds()` | The box around the bent mesh this frame, in the mesh's own space: its lowest and highest corner. `None` before the first frame. `puppet` measures how far the fish bends with it |

### In Blender: an armature

Set it up the ordinary way:

1. Add an **Armature** and edit its bones. Give the ones the game will ask for a name
   ([Bone names](#bone-names)).
2. Parent the mesh to the armature (**Ctrl+P → With Automatic Weights**, or with empty
   groups and paint them yourself): the mesh gets an **Armature** modifier and one
   vertex group per bone.
3. Animate the bones in Pose Mode and push each action down to an NLA track on the
   **armature** object, named as the animation
   ([In Blender: tracks become animations](../animation.md#in-blender-tracks-become-animations)).
4. Keep the armature and the mesh in the same exported collection (a
   [`CH_<Name>` collection](../blender/names.md#ch_name-collections) for a character).

What to keep in mind:

- **Two bones per corner.** Blender allows four; the converter keeps the two strongest
  and scales them to add up to one. Paint weights so that no corner needs more.
- **A few hundred triangles.** Bending is done on the main CPU. `CH_Lumen` in
  `examples/puppet` is 200 triangles on 5 bones; the flag in `examples/scene` is 24
  triangles on 4.
- A bent mesh is always shaded smoothly.
- A character made of **separate rigid parts**, each animated as an object, has no
  armature and costs no bending at all: `CH_Walker` in `examples/scene` is built that
  way, six boxes with their own tracks.

### Settings and defaults

There is nothing to set. These are fixed:

| | |
|---|---|
| Bones per corner | 2: the two strongest of Blender's four, scaled to add up to one |
| Bones in an armature | at most 256 |
| Armatures in a file | at most 255 |
| Shading of a bent mesh | always smooth |

### Try changing

The first row is a change to `examples/puppet/src/lib.rs`, run with `./x pc puppet --test`
(10 checks pass as it stands). The others are about the file from Blender: the one about
the modifier was run on a file so changed, the rest are read from the converter's code.

| Change | What you see | What the checks report |
|---|---|---|
| A second fish that nobody plays: after `scenes.spawn_under(fish, puppet, &mut commands);` add `let other = commands.spawn(Transform::from_xyz(0.0, 0.9, 0.0)).id();` and `scenes.spawn_under(fish, other, &mut commands);` | Two fish, one above the other. The lower one swims; the upper one hangs straight in its rest pose, because its own player was never told to play. They share one mesh and bend separately (picture below); 559 triangles on screen, not 359 | 1 fails: "the fish's mesh hangs on five bones", which counts one `Skin` and finds two |
| In Blender, a corner painted onto three or four bones | It follows its two strongest only, their shares scaled to add up to one | Nothing: the build prints no note (the part of `convert` in `tools/gltf2scene.py` that reads `WEIGHTS_0`) |
| The armature left outside the exported collection | No game: the build stops with `gltf2scene: armature 'X': a bone is outside the exported scene` | (`convert`, its part "Armatures") |
| The Armature modifier applied before the export | A stiff mesh in its rest pose, and bones that move nothing: the file has no armature for the mesh, so it gets no `Skin` | In `puppet`, no check line at all: `checks` waits for a `Skin` that never comes, and the test ends with `TIMEOUT or crash before a result` |
| A bone number above 255 in an armature | No game: the build stops with `mesh 'X': more than 256 bones in one armature` | (`convert`, where it reads `JOINTS_0`) |

![Two lantern fish over sand, one above the other, under the name SWIM: the upper one is straight, the lower one's tail is swung towards the viewer](../images/animation/puppet-two-fish.png)
*The first row at frame 60, during "Swim": the lower fish is played and bends, its copy
above it stands in the rest pose.*

### Common mistakes

- **The build stops with `armature 'X': a bone is outside the exported scene`.** The
  armature is not in the collection that is exported: move it in beside its mesh.
- **A joint collapses or a corner lags behind.** The corner was weighted to three or
  four bones and lost the weaker ones. Paint it onto two.
- **The mesh does not bend at all.** It has no Armature modifier, or the modifier was
  applied before the export: then the file has a plain mesh and bones that move nothing.
- **Sharp edges turned soft.** A bent mesh is always shaded smoothly. Model the edge
  with geometry, or build the part as a separate rigid object.

### Used in

Every example in which `Skin` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`draw-distance`](../draw-distance.md#the-draw-distance-example) | `Skin` at `examples/draw-distance/src/lib.rs` line 574 | Its checks look at the reed's skin while it is out of range |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `Skin` at `examples/extras/src/lib.rs` line 427 | Measures how wide the fish bends while two animations are mixed |
| [`occluders`](../occluders.md#the-occluders-example) | `Skin` at `examples/occluders/src/lib.rs` line 744 | Its checks look at the reed's skin while it is hidden |
| [`puppet`](#the-puppet-example) | `Skin` at `examples/puppet/src/lib.rs` line 196 | Shows the bone count, and measures with `bounds()` how far each animation bends the fish |
| [`scene`](../examples/scene.md) | `Skin` at `examples/scene/src/lib.rs` line 255 | The flag: 24 triangles on four bones, checked to be bent and to keep moving |
| [`workflow`](../workflow/example.md#the-workflow-example) | `Skin` at `examples/workflow/src/lib.rs` line 343 | Its checks: each guard's meshes have their skin |

The figures of `climb`, `feet` and `layers` are boned meshes too; their code never
names `Skin`, because there is nothing to do with one.

### What it costs

- Console status: **run on a real PlayStation 2** (`puppet` and `scene` passed their
  checks there).
- The mesh is bent once a frame on the main CPU, with the help of its vector unit
  [VU0](../vu0.md): once for each position of the mesh, not for each triangle corner. The
  bent copy belongs to the entity, so two characters that share a mesh bend separately,
  and each costs its own bending.
- With the vector maths on VU0, a frame's work in `puppet` went from 3,970 to 3,434
  microseconds on a console (three runs each; from `CHANGELOG.md`).
- Four bones per corner were looked at and left out, because they cannot be had without
  slowing down every boned mesh: the file would need four bone numbers and three shares
  per corner (now two and one), and the bending loop would do up to twice the matrix
  work per corner or take a branch per corner to avoid it.
- A game without a boned mesh has none of this code.

## Bone names

The rule that lets the game find a bone. Like the animation's name it is a naming rule,
not a custom property.

### What it does

Each bone of an armature becomes an entity with the bone's name. The game uses the name
to hang something on the bone, to say which part of the body an animation layer moves,
or to find the bone for feet and hands.

### Where to put it in Blender

It is the name of a **bone** of an armature (Edit Mode or Pose Mode, the Bone tab). The
armature must be in the exported collection with its mesh.

### Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included: `Hand.R`, `Torso` |
| Default | Blender names new bones `Bone`, `Bone.001`: rename the ones the game asks for |

### What it becomes in the game

Bevy's `Name` on the bone's entity. It is what
[`BoneAttachment::new(character, "<name>")`](mixing-and-events.md#things-attached-to-bones) and
[`BoneMask::from_bone("<name>")`](layers.md#animation-layers) look for, what
`scenes.entity_named(player, "<name>")` finds, and what [`FootIk` and `HandIk`](../ik.md)
are given.

### Example

In `examples/puppet/art/Lumen.blend`, the armature `LumenRig` has five bones in a chain
along the fish's spine:

```text
Head ─ Body ─ Hip ─ Tail ─ Fin
```

`examples/layers` names its fourteen in its script; each row is a bone, its parent,
where it starts and how it is turned:

From `examples/layers/make-assets.py`, lines 79-84:

```python
    bones = [
        ("Root", None, (0, 0, 0), (0, 0, 0, 1)),
        ("Hips", "Root", (0, hips_y, 0), (0, 0, 0, 1)),
        ("Torso", "Hips", (0, 0.05, 0), (0, 0, 0, 1)),
        ("Head", "Torso", (0, 0.55, 0), (0, 0, 0, 1)),
    ]
```

### The same from code

Bones cannot be made in code either; they come with the file. Code finds them. With the
player of the scene's root, `entity_named` is a lookup in a sorted list, with no walk
over entities:

From `examples/layers/src/lib.rs`, lines 318-321:

```rust
    let bone = |copy: usize, name: &str| -> Option<Transform> {
        let entity = scenes.entity_named(players[copy]?, name)?;
        transforms.get(entity).ok().copied()
    };
```

A query over `Name` finds them too, in every copy of the character at once; `puppet`
checks its five that way:

From `examples/puppet/src/lib.rs`, lines 268-274:

```rust
    let bones = ["Head", "Body", "Hip", "Tail", "Fin"];
    t.check(
        "every bone is an entity with its name from Blender",
        bones
            .iter()
            .all(|bone| names.iter().any(|name| name.as_str() == *bone)),
    );
```

### What the converter and the loader do

1. Blender's exporter writes every bone as a glTF node with the bone's name, and lists
   the armature's bones as the "joints" of a skin.
2. At build time `convert` in `tools/gltf2scene.py` writes each node as an object of the
   scene file with its name, and (its part "Armatures") for each armature the object
   number of every bone with the matrix that takes a corner from the mesh's rest pose
   into that bone's space. The part that reads `JOINTS_0` and `WEIGHTS_0` keeps each
   corner's two strongest bones.
3. At load time `parse` in `crates/bevy_ps2/src/scene.rs` reads the objects, and the
   loader sorts their names once for `Scenes::object_named`.
4. At spawn time `Scenes::spawn_under` makes an entity for every object with
   `Name::new(<its name>)`, and gives the mesh its `Skin` with the bones' entities.

### Try changing

| Change | What happens |
|---|---|
| A name no bone has, in an attachment: `BoneAttachment::new(puppet, "Fine")` in `examples/extras` | The line `BoneAttachment: no object called "Fine"` is printed once, and the box stays where its own `Transform` puts it in the world. The check "the box follows the fin" fails (run) |
| A name no bone has, in a mask: `BoneMask::from_bone("Spine")` in `examples/layers` | Nothing is printed; the layer moves no bone and its `mask_size()` is 0. Two checks fail (run: the first row of the table under [Animation layers](layers.md#animation-layers)) |
| A name no bone has, in `scenes.entity_named` | `None` (`Scenes::object_named` in `crates/bevy_ps2/src/scene.rs`) |
| Different capitals (`"fin"` for `Fin`) | The same as a name no bone has: names are compared exactly |
| A bone renamed in Blender, the code left alone | Every animation still moves it, because animations name their bones by number in the file (`convert` in `tools/gltf2scene.py`); the code that asks for the old name finds nothing |
| A bone of an armature that is not in the exported collection | The build stops: `gltf2scene: armature 'X': a bone is outside the exported scene` (`convert`, its part "Armatures") |

### Common mistakes

- **`Hand.R` in Blender, `Hand_R` or `hand.r` in code.** Names are compared letter for
  letter.
- **Two objects of one file with the same name** cannot happen in Blender for objects,
  but a bone may be called as an object is (a bone `Torso` and a mesh `Torso`):
  `entity_named` then finds one of the two. Give them different names.
- **Asking before the character is spawned.** `entity_named` needs the root's
  `AnimationPlayer`, which is there once the commands of `spawn_under` have been
  applied: not in the system that called it.

### Used in

Every example in which `BoneAttachment`, `BoneMask` or `.entity_named` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../climbing/climb.md#the-climb-example) | `.entity_named` at `examples/climb/src/lib.rs` line 544 | Finds `LowerArm.L` and `LowerArm.R` to measure where the hands are |
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `BoneAttachment` at `examples/extras/src/lib.rs` line 310 | Hangs a box on the fish's bone `Fin` |
| [`feet`](../ik.md#the-feet-example) | `.entity_named` at `examples/feet/src/lib.rs` line 349 | Finds `Foot.L` and `Foot.R` to measure each foot's gap to the floor |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `.entity_named` at `examples/hitboxes/src/lib.rs` line 258 | The hit area hangs on the bone `Blade` |
| [`layers`](layers.md#the-layers-example) | `BoneMask` at `examples/layers/src/lib.rs` line 56; `.entity_named` at line 319 | A mask from `Torso` and all under it; the checks compare the copies' bones by name |
| [`levels`](../levels/example.md#the-levels-example) | `.entity_named` at `examples/levels/src/lib.rs` line 393 | Not a bone: finds the level's object `Hut`, to show that any object's name works |
| [`ragdoll`](../collision/ragdolls.md#the-ragdoll-example) | `.entity_named` at `examples/ragdoll/src/lib.rs` line 639 | Finds the bone each limb of the ragdoll moves |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `.entity_named` at `examples/reactions/src/lib.rs` line 485 | The steps' sound comes from `FootL` |
| [`states`](states.md#the-states-example) | `BoneMask` at `examples/states/src/lib.rs` line 67; `.entity_named` at line 663 | The upper body, from `Torso` up, plays the aim |

### Limits and messages

- At most 256 bones in an armature and 255 armatures in a file:
  `gltf2scene: mesh 'X': more than 256 bones in one armature` and
  `gltf2scene: more than 255 armatures in one file` stop the build.
- `gltf2scene: armature 'X': a bone is outside the exported scene` stops the build: move
  the armature into the collection.
- A name is at most 255 bytes.

## The `puppet` example

### What it shows

A character on bones, and everything an `AnimationPlayer` can do: a lantern fish bent by
a five-bone armature from Blender, with three animations to step through, faster,
slower, backwards and paused. The top line names the animation; the bottom line shows
the time into it, its length, the speed, the bone count and the triangles on screen.

![A blue-green lantern fish above sand and rocks; the name ROLL above it, a line of small numbers below](../images/examples/puppet.png)
*The fish in "Roll", turned about its spine.*

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc puppet --run` |
| In a browser | `./x web puppet --run` |
| On a console | `./x ps2 puppet --release --run` |
| Its checks | `./x pc puppet --test`, `./x web puppet --test`, `./x ps2 puppet --release --test` |

### Controls

| Controller | PC keys | Does |
|---|---|---|
| D-pad left, right | left and right arrow | The previous, the next animation |
| D-pad up, down | up and down arrow | Faster, slower, in steps of a quarter, from 3 to −3; below zero it plays backwards |
| ✕ | Space | Pause and resume |
| Left stick | A and D | Turn the fish |

In a test and on a console a script plays the first 170 frames: each animation in turn,
then a pause of ten frames; the controller is ignored until it is over. In the PC's
window and on the web page the fish waits for you from the start; F1 (or "Play by
itself" on the page) starts the script
([Games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves)).

### Its assets

| File in `assets/` | What it is | Made from |
|---|---|---|
| `characters/CH_Lumen.glb` | The fish: one mesh of 200 triangles, the armature `LumenRig` with five bones, and the animations `Idle` (2 s), `Swim` (1 s) and `Roll` (1.5 s) | The collection `CH_Lumen` of `art/Lumen.blend` |
| `levels/LVL_Tank.glb` | Sand, three rocks, a camera and a sun | The collection `LVL_Tank` of the same file |

To change them, open `art/Lumen.blend`, edit, and choose **File → Export → Export All
Collections**; the next `./x` build converts the new files.

### A tour of the source

Everything is in `examples/puppet/src/lib.rs`. `main` registers three systems:

From `examples/puppet/src/lib.rs`, lines 87-93:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(DEEP))
        .add_systems(Startup, setup)
        .add_systems(Update, (direct, labels).chain())
        .add_systems(First, checks)
        .run();
```

`setup` runs once and loads and spawns the tank and the fish (quoted under
[Bones and skins](#spawn-a-boned-character)), then keeps what the other systems
need in a resource: the fish's `SceneId`, the names of its animations, which one is
current, the speed and whether it is paused. `direct` then `labels` run every frame in
that order (`.chain()`), so the text shows what was just chosen. `checks` is in `First`,
the start of the next frame, when the frame before is complete.

**`direct`** decides the animation and its speed. Its first half only fills in `step`
(how many animations to move on) and the fields of `Stage`, from the script or from the
controller. The script is a list of frames:

From `examples/puppet/src/lib.rs`, lines 144-152:

```rust
    if stats.frame <= CHECK_FRAME && bevy_ps2::self_play() {
        // The script: each animation for 40 frames, then a pause of 10 in the last one.
        match stats.frame {
            1 => step = Some(0),
            40 | 80 => step = Some(1),
            130 => stage.paused = true,
            140 => stage.paused = false,
            _ => {}
        }
```

`bevy_ps2::self_play()` is true in a test, on a console, and after F1. The second half
is the part to copy: it is everything this example does to the player.

From `examples/puppet/src/lib.rs`, lines 178-188:

```rust
    if let Some(step) = step {
        stage.current = (stage.current + step) % count;
        // Animations are started by number; the number is looked up by name.
        if let Some(number) = scenes.animation(stage.fish, &stage.animations[stage.current]) {
            player.play(number);
        }
    }
    let speed = if stage.paused { 0.0 } else { stage.speed };
    if player.speed != speed {
        player.speed = speed;
    }
```

`play` is called only in a frame with a step. A pause is speed 0: the time stands still
and the pose is held. The speed is written only when it differs, so that the player is
not marked as changed every frame.

**`labels`** reads the player back: `player.playing()` gives the number, from which
`scenes.animation_length` gives the length, and `player.time` is shown beside it. It
rewrites the text every fifth frame or when `Stage` changed.

**`checks`** measures the bent mesh every frame while the script plays, with
`skin.bounds()`, and keeps the widest and tallest it saw for each animation:

From `examples/puppet/src/lib.rs`, lines 242-249:

```rust
    if let (Some(number), Some((low, high))) = (player.playing(), skin.bounds())
        && number < 3
        && player.time > 0.2
    {
        seen.played[number] = true;
        seen.width[number] = seen.width[number].max(high.x - low.x);
        seen.height[number] = seen.height[number].max(high.y - low.y);
    }
```

At frame 170 it reports, and the fish is yours.

### What it checks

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

What they prove:

- **The first three** prove that the file arrived whole: one `Skin` with five bones, an
  entity called `Head`, `Body`, `Hip`, `Tail` and `Fin`, and animations of 2, 1 and 1.5
  seconds (48, 24 and 36 frames at Blender's 24 a second).
- **"the script played all three"** proves that `play` by a looked-up number works for
  each, and that time moved past 0.2 seconds in each.
- **"swimming bends…" and "rolling turns…"** prove that the bones really bend the mesh,
  and differently per animation. At rest the fish is 0.68 m from side to side; idling
  stays inside that, swimming reaches 0.91 m, and rolling lays the tall tail fin on its
  side (1.40 m).
- **"speed 0 holds the pose" and "and it moves on afterwards"** prove pausing: the
  player's time is the same at frames 132 and 139, and different again at 170 with the
  speed back at 1.
- **The last two** prove that it is all drawn: 200 triangles or more, and a pixel in the
  middle of the screen that is not water.

### Ideas to change

The "Try changing" tables under [Animations from Blender](../animation.md#animations-from-blender)
and [Bones and skins](#bones-and-skins) have more edits to this example. Others:

| Change | What happens |
|---|---|
| Leave "Roll" out of the script: `40 \| 80 => step = Some(1),` becomes `40 => step = Some(1),` | The script stays on "Swim" to its end. 2 checks fail: "the script played all three" and "rolling turns the whole fish about its spine" |
| Never end the pause: delete the line `140 => stage.paused = false,` | The fish holds its pose from frame 130 and the bottom line says `(PAUSED)` until you press ✕. 1 check fails: "and it moves on afterwards" |
| Finer speed steps: both `0.25` in `direct` become `0.05` | D-pad up and down change the speed by a twentieth. The script does not press buttons, so all 10 checks pass |
| Turn faster: `stick * 2.5` becomes `stick * 6.0` | The left stick spins the fish more than twice as fast. All 10 checks pass |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 120 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 137; `.animation` at line 181 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 181 |
| [Bones and skins](#bones-and-skins) | `Skin` at `src/lib.rs` line 196 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Lumen.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 88 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 98; `SceneId` at line 55 |
| [`LVL_<Name>` collections](../blender/names.md#lvl_name-collections) | the file `assets/levels/LVL_Tank.glb` |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Lumen.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 132 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 135; `GamepadButton` at line 154 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 144 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 258 |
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

### Console status

Passed on a real PlayStation 2.

### Files

`examples/puppet/src/lib.rs`; `assets/` holds the fish and its tank; `art/Lumen.blend` is
the source. [The examples' gallery](../gallery.md) runs it in a web page, with its code
beside it.
