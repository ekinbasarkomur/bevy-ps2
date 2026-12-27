# Animation layers

A blend mixes whole poses. To aim while walking, crouching or running without an
animation for each pair, put the aim on the upper body only, over whatever the legs
play. That is a **layer**: another animation on part of the body, with its own time,
speed and weight, and a **mask** that names its bones.
[`AnimationLayers`](../reference.md#animationlayers) goes on the entity with the player
and holds up to eight of them. A game without it has none of its code, and players
without it are moved as before.

![Five box figures in a row on grass and four more behind them, under two lines of text: in the front row the first, the fourth and the fifth hold their arms out, the second and the third let them hang and swing](../images/examples/layers.png)
*`examples/layers`, the front row from the left: walk with the aim on top; walk alone; walk with the
layer at weight 0; the aim alone; walk, aim and a breath added on top.*

## Start a layer

A layer is in a numbered slot; the game chooses the numbers. A mask can be a constant.
These are the names `examples/layers` gives its two slots and its mask:

From `examples/layers/src/lib.rs`, lines 52-58:

```rust
/// The layer slots: the game numbers its own.
const AIM: usize = 0;
const BREATHE: usize = 1;
/// The upper body: the torso and all under it (head, arms).
const UPPER: BoneMask = BoneMask::from_bone("Torso");
/// The seconds the aim takes to come in.
const FADE: f32 = 0.5;
```

The component goes on the entity the character is spawned under. The example has nine copies
of its figure (five in front, four behind), and all but two get it:

From `examples/layers/src/lib.rs`, lines 137-149:

```rust
    for n in 0..COPIES {
        let at = if n < 5 {
            Vec3::new((n as f32 - 2.0) * 1.3, 0.0, 0.0)
        } else {
            Vec3::new((n as f32 - 6.0) * 1.3, 0.0, -1.6)
        };
        let mut entity = commands.spawn((Place(n), Transform::from_translation(at)));
        if n != 1 && n != 3 {
            entity.insert(AnimationLayers::new());
        }
        let root = entity.id();
        scenes.spawn_under(figure, root, &mut commands);
    }
```

And once the players are there, each copy is started. `walk`, `aim` and `breathe` are
animation numbers from `scenes.animation`; `layers` is the copy's `AnimationLayers`, if
it has one:

From `examples/layers/src/lib.rs`, lines 190-212:

```rust
    for (copy, mut player, layers) in &mut copies {
        player.play(if copy.0 == 3 { aim } else { walk });
        let Some(mut layers) = layers else { continue };
        match copy.0 {
            0 => {
                layers.layer(AIM, aim, 0.0, UPPER).fade_to(1.0, FADE);
            }
            2 => {
                layers.layer(AIM, aim, 0.0, UPPER);
            }
            5.. => {
                layers.layer(AIM, aim, 1.0, UPPER);
            }
            _ => {
                layers.layer(AIM, aim, 1.0, UPPER);
                layers
                    .layer(BREATHE, breathe, 1.0, BoneMask::all())
                    .with_mode(LayerMode::Additive);
            }
        }
    }
    story.started = true;
}
```

- The **player** plays the base: "Walk" for the legs and everything else.
- `layers.layer(slot, animation, weight, mask)` makes the layer in that slot play an
  animation on the bones of a mask, held at a weight from 0 (nothing: the pose under
  it, exactly) to 1 (the layer's pose). It returns the `Layer`, to set more on it.
  Every part changes only if it differs, so a game can call it every frame with a new
  weight.
- **Copy 0** starts the aim at weight 0 and eases it to 1 over half a second:
  `fade_to(weight, seconds)`. This is the usual way to bring a layer in and out.
- **Copy 2** holds the same layer at weight 0, to show that it changes nothing.
- **Copy 4** has two layers. Each goes over the result of the slots before it: first
  the aim on the upper body, then a breath on every bone (`BoneMask::all()`), in
  **additive** mode.
- **Copies 5 to 8** (behind) start with the aim at weight 1, to lose it later.

## Masks

A [`BoneMask`](../reference.md#bonemask) names bones as they are in Blender, any names:

| Mask | Picks |
|---|---|
| `BoneMask::from_bone("Torso")` | that bone and everything under it |
| `BoneMask::bones(&["UpperArm.L", "LowerArm.L"])` | exactly those |
| `.and_below("Neck")`, `.and_bone("Hips")` | more, with or without what is under it |
| `.except_below("Head")` | takes a bone and what is under it back out |
| `BoneMask::all()` | every object of the scene |
| `BoneMask::none()` | nothing, to build on |

"Under it" follows the bones' parents in Blender. In the figure of `examples/layers`
the arms and the head are children of `Torso`, so one name picks the upper body:

```text
Root ─ Hips ─ Torso ─ Head
            │       ├ UpperArm.L ─ LowerArm.L
            │       └ UpperArm.R ─ LowerArm.R
            ├ Thigh.L ─ Shin.L ─ Foot.L
            └ Thigh.R ─ Shin.R ─ Foot.R
```

A mask is made without allocating, so it can be a constant or made every frame. The
names are applied in order: the `bones` list first, then each name as it was added. A
mask is matched against the scene once, the first frame its layer plays at a weight
above 0; `layer.mask_size()` then says how many objects it picked. A name the scene
does not have picks nothing, without a message, so **a `mask_size()` of 0 on a layer
that has played means a name is wrong**. (For `BoneMask::all()` the number is not exact as the
engine stands: it is rounded up to a multiple of 32, so the example's 16 objects are
reported as 32.) Names made while the game runs (read from a
file) must live as long as the game: `String::leak` them once.

## Override or additive

By default (`LayerMode::Override`) a layer puts its pose **in place of** what is under
it, on the masked bones. A masked bone that its animation does not move stands as in
the file, as with a blend. In between 0 and 1 the two poses are mixed as a blend mixes.

`.with_mode(LayerMode::Additive)` instead **adds** what its animation changes from the
rest pose, times the weight: a breath, a flinch, a lean that goes on top of whatever
plays. Bones its animation does not move are left alone. Author an additive animation
as the change from the rest pose: "Breathe" in the example keys nothing but the torso,
tipping back 4 degrees and returning.

## Easing, speed and staying in step

A layer has its own `time`, `speed` and `repeat`, as a player has.

- `fade_to(weight, seconds)` eases the weight; `speed_to(speed, seconds)` eases the
  speed. Both go along `layer.ease`, which is `Ease::SmoothStep` unless you set another
  ([Tweens](../time/tweens.md#tweens) lists the curves). Asking again for where it is already
  going changes nothing.
- `hold(weight)` sets the weight at once and ends a fade; `fading()` says whether one
  is under way.
- `in_step = true` keeps the layer as far through its animation as the player is
  through its own (as a blend's `in_step`); `speed` is then not used.
- `stop()` ends a layer; `layers.stop_all()` ends them all. However a layer goes out (eased to
  0, set to 0, stopped, or the whole `AnimationLayers` component removed), the bones that only
  it moved go back to where they stand in the file: it leaves no pose behind.
- `layers.get(slot)` and `get_mut(slot)` give a layer that has been made, to read or to
  change:

From `examples/layers/src/lib.rs`, lines 227-233:

```rust
        if copy.0 == 0
            && gamepad.just_pressed(GamepadButton::South)
            && let Some(layer) = layers.get_mut(AIM)
        {
            let to = if layer.weight > 0.5 { 0.0 } else { 1.0 };
            layer.fade_to(to, FADE);
        }
```

With an `AnimationBlend` on the same entity, the blend's mix is the base and the layers
go over it.

## Settings and defaults

| Member | Default | What it is |
|---|---|---|
| `layers.layer(slot, animation, weight, mask)` | | The layer in a slot plays an animation on a mask at a weight |
| `layers.slot(slot)` | | The layer in a slot, made empty if it is not there |
| `weight` | 0 | 0 is the pose under it, exactly; 1 is the layer's pose |
| `mode` | `LayerMode::Override` | Or `Additive` |
| `ease` | `Ease::SmoothStep` | The curve of `fade_to` and `speed_to` |
| `time`, `speed`, `repeat` | 0, 1, `true` | As the player's own |
| `in_step` | `false` | Keep as far through its animation as the player is through its own |
| `mask_size()` | 0 until it has played | How many objects the mask picked |
| `MAX_LAYERS` | 8 | Slots in one `AnimationLayers`: 0 to 7 |
| `MASK_NAMES` | 8 | Names in one mask besides a `bones` list; more are left out |

## Try changing

Each row is one change to `examples/layers/src/lib.rs`, run with `./x pc layers --test`;
put the file back with `git checkout examples/layers`. As it stands all 10 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| A name no bone has: `BoneMask::from_bone("Torso");` becomes `BoneMask::from_bone("Spine");` | The first copy walks like the second, arms swinging, though the text says `AIM LAYER 1.00`. Nothing is printed about the name; the report line says `mask picked 0 objects` | 2 fail: "the mask from "Torso" picked the torso, the head and the four arm bones" and "bones under the mask follow the layer's animation (1e-4)" |
| Keep the head out: `BoneMask::from_bone("Torso").except_below("Head");` | The first copy aims as before, but its head stays upright as the walk has it, not tipped as the aim has it. `mask picked 5 objects` | The same 2 fail |
| The whole body: `BoneMask::all();` | The first copy's legs stand still: it is the fourth copy now, because "Aim" keys the legs at rest. The fifth copy's legs stop too | 2 fail: "the mask from "Torso" picked…" and "bones outside the mask follow the base (1e-4)" |
| A slow fade: `const FADE: f32 = 0.5;` becomes `10.0` | The first copy's arms rise over ten seconds, and the number after `AIM LAYER` creeps up | 4 fail: "the aim layer eased in and holds at weight 1", the two about bones under and outside the mask (no frame was compared: the fade was not over), and "the additive breath…" |
| The breath in place of the pose, not added: `.with_mode(LayerMode::Additive)` becomes `.with_mode(LayerMode::Override)` | The fifth copy stands with its arms down, only its torso tipping slowly: the breath layer covers every bone, and a bone its animation does not move is put as it stands in the file (picture below) | 1 fails: "the additive breath turns the torso up to 4 degrees, about its x axis only" (the torsos were 0.226 rad apart, not 0.07) |
| The breath under the aim: swap the slots, `const AIM: usize = 1;` and `const BREATHE: usize = 0;` | The fifth copy no longer breathes: slot 0 adds the breath first, then the aim in slot 1 puts its own pose in place of it on the torso. The text still says `BREATH 1.00` | 1 fails: "the additive breath…" (the torsos were 0.0007 rad apart) |
| The aim in step with the walk: after `.fade_to(1.0, FADE)` add `.in_step = true` (the line becomes `layers.layer(AIM, aim, 0.0, UPPER).fade_to(1.0, FADE).in_step = true;`) | The first copy's small sway of the arms now takes 1.2 seconds, the length of "Walk", not the 2 seconds of "Aim": the layer is kept as far through its animation as the player is through its own | 1 fails: "bones under the mask follow the layer's animation (1e-4)", by 0.014: the fourth copy still plays "Aim" at its own pace |

![The same five figures; the fifth now stands with its arms hanging down](../images/animation/layers-breathe-override.png)
*The fifth row at frame 150: with the breath in `Override` mode the fifth copy has lost
its walk and its aim. Compare the picture at the top of this part.*

## Common mistakes

- **The layer does nothing.** Its weight is 0 (the default of a new slot), or the mask
  picked nothing: print `layer.mask_size()`.
- **The whole body takes the layer's pose.** The mask is `BoneMask::all()`, or it names
  the root bone, and everything is under the root.
- **The legs freeze when the aim comes in.** The aim animation keys the legs and the
  mask includes them. A mask keeps them out whatever the animation keys.
- **An additive layer throws the character about.** Its animation was authored as a
  full pose, not as a change from the rest pose.
- **A layer's events never arrive.** Layers send none; put the event in the base
  animation, or declare it in code and watch the layer's `time` yourself.
- **A panic `layer slot 8 is past MAX_LAYERS`.** Slots are numbered 0 to 7.

## Used in

Every example in which `AnimationLayers`, `Layer`, `BoneMask` or `LayerMode` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`layers`](#the-layers-example) | `AnimationLayers` at `examples/layers/src/lib.rs` line 145; `BoneMask` at line 56; `LayerMode` at line 207 | An aim on the bones under `Torso` over a walk, eased in; the same at weight 0; and an additive breath on every bone |
| [`states`](states.md#the-states-example) | `AnimationLayers` at `examples/states/src/lib.rs` line 373; `BoneMask` at line 67 | An aim on the bones under `Torso`, brought in and out by the state of the upper body |

## What it costs

- Console status: **passed on a console**, in `layers` (27 December 2026). The time is inside
  `late_micros` of the [frame counters](../debugging/counters-and-example.md#frame-counters).
- Each layer at a weight above 0 samples one more animation a frame, and its mask costs
  a bit test a bone. A layer at weight 0 costs almost nothing.
- Only bones that the player, the blend or a layer moves are written, and only when
  they change, so a still character is not bent again.
- Nothing is allocated per frame once every layer has played: the lists are kept and
  reused.

## The `layers` example

### What it shows

Animation layers, with the proof beside them: nine copies of one figure, five in a row at the
front, and four more behind them that lose their layer halfway through.

![Five box figures in a front row and four behind them on grass, two lines of text above them: AIM LAYER 1.00 and BREATH 1.00](../images/examples/layers.png)
*Frame 140: copies 1 to 5 in front, from the left; 6 to 9 behind them.*

| Copy | Plays | Why it is there |
|---|---|---|
| 1 | "Walk", and a layer with "Aim" on the bones under `Torso`, eased in over half a second | The feature |
| 2 | "Walk" alone | What the legs of copy 1 must match |
| 3 | "Walk", and the same layer held at weight 0 | Must be copy 2 exactly |
| 4 | "Aim" alone, on the whole body | What the upper body of copy 1 must match |
| 5 | As copy 1 at weight 1, and a second layer that adds "Breathe" on every bone | Additive mode |
| 6 to 9, behind | "Walk", with the aim layer at weight 1 until frame 150. Then it goes: eased out over 0.3 seconds, set to 0 at once, stopped, and for the ninth the whole component is removed | From then on each must be copy 2 exactly: a layer that is gone leaves nothing behind |

The two lines of text show the weight of copy 1's aim and of copy 5's breath.

### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc layers --run` |
| In a browser | `./x web layers --run` |
| On a console | `./x ps2 layers --release --run` |
| Its checks | `./x pc layers --test`, `./x web layers --test`, `./x ps2 layers --release --test` |

### Controls

| Controller | PC key | Does |
|---|---|---|
| ✕ | Space | Eases the first copy's aim layer out, or in again, over half a second |
| □ | C | Eases the fifth copy's breathing off or on, over 0.3 seconds |

Nothing needs a controller: the figures walk and aim by themselves. In a test and on a
console the buttons are ignored for the first 300 frames, while the checks compare.

### Its assets

One file, `assets/characters/CH_Layered.glb`, written by `examples/layers/make-assets.py`
as Blender would export it: 180 triangles of boxes on fourteen bones, each box hanging
on one bone, and three animations made for layering.

| Animation | Length | What it keys |
|---|---|---|
| `Walk` | 1.2 s | The legs stride on the spot, the arms swing against them, the torso turns a little |
| `Aim` | 2 s | Both arms out forwards, the torso leaning in, the head still; the legs are keyed at rest |
| `Breathe` | 2 s | Only the torso: back 4 degrees and forwards again |

"Aim" keys the legs on purpose: played alone it is a figure standing and aiming, and
the mask from `Torso` is what keeps those keys out of copy 1. To change the figure,
edit the script and run `python3 examples/layers/make-assets.py`; the next build
converts the new file.

### A tour of the source

Everything is in `examples/layers/src/lib.rs`.

From `examples/layers/src/lib.rs`, lines 113-120:

```rust
    App::new()
        .add_plugins(Ps2Plugin)
        .insert_resource(ClearColor(SKY))
        .init_resource::<Story>()
        .add_systems(Startup, setup)
        .add_systems(Update, (start, controls, take_out, hud))
        .add_systems(First, (watch, checks).chain())
        .run();
```

**`setup`** (in `Startup`) makes the ground, loads the figure, spawns the nine copies
(quoted under [Animation layers](#animation-layers)), a camera and the two lines of
text. `Place(n)` on each copy says which one it is.

**`start`** (in `Update`) waits until all nine players exist, then starts them in one
frame, so that every animation is as far through as the others; the checks depend on
that. It is the third quote under [Animation layers](#animation-layers). A missing
animation stops the game with a message, not silently:

From `examples/layers/src/lib.rs`, lines 184-189:

```rust
    let number = |name: &str| {
        scenes
            .animation(figure.0, name)
            .unwrap_or_else(|| panic!("no animation {name}"))
    };
    let (walk, aim, breathe) = (number("Walk"), number("Aim"), number("Breathe"));
```

**`controls`** eases the two layers in and out with `get_mut` and `fade_to` (quoted
above). **`hud`** reads `layer.weight` every fifth frame and writes it on screen.

**`take_out`** runs every frame and does its work in one, frame 150: the four copies at the
back lose their aim layer, each another way:

From `examples/layers/src/lib.rs`, lines 255-274:

```rust
        if copy.0 == 8 {
            // The component itself goes: the bones only its layer moved go back too.
            commands.entity(entity).remove::<AnimationLayers>();
            continue;
        }
        let Some(layer) = layers.get_mut(AIM) else {
            continue;
        };
        match copy.0 {
            5 => {
                layer.fade_to(0.0, 0.3);
            }
            6 => {
                layer.fade_to(0.0, 0.0);
            }
            7 => layer.stop(),
            _ => {}
        }
    }
}
```

**`watch`** (in `First`, every frame up to 300) is the proof. It reads the `Transform`
of a bone of a copy by name:

From `examples/layers/src/lib.rs`, lines 318-321:

```rust
    let bone = |copy: usize, name: &str| -> Option<Transform> {
        let entity = scenes.entity_named(players[copy]?, name)?;
        transforms.get(entity).ok().copied()
    };
```

and compares. From the first frame, every bone of copy 3 must **equal** the same bone of
copy 2. Once copy 1's fade is over, its six bones under the mask are compared with copy
4's and its other eight with copy 2's:

From `examples/layers/src/lib.rs`, lines 356-369:

```rust
    for name in MASKED {
        if let (Some(a), Some(b)) = (bone(0, name), bone(3, name)) {
            story.masked_off = story.masked_off.max(apart(&a, &b));
        } else {
            story.masked_off = f32::MAX;
        }
    }
    for name in UNMASKED {
        if let (Some(a), Some(b)) = (bone(0, name), bone(1, name)) {
            story.unmasked_off = story.unmasked_off.max(apart(&a, &b));
        } else {
            story.unmasked_off = f32::MAX;
        }
    }
```

`apart` is the difference of two poses as one number: how far apart the two turns are,
plus the distance in metres. For the breath, `watch` works out the turn that takes copy
1's torso to copy 5's, and notes its angle and how far its axis is from x.

**`checks`** (after `watch`, at frame 300) prints what `watch` gathered and reports.

### What it checks

10 checks (`./x pc layers --test`); the program prints each with `ok` or `FAIL`:

- the mask from "Torso" picked the torso, the head and the four arm bones
- the aim layer eased in and holds at weight 1
- the legs walk (more than 0.3 rad from rest)
- bones under the mask follow the layer's animation (1e-4)
- bones outside the mask follow the base (1e-4)
- a layer at weight 0 leaves the base exactly as it is
- the additive breath turns the torso up to 4 degrees, about its x axis only
- a layer taken out leaves no pose behind: eased out, at once, or stopped (1e-6)
- removing the whole AnimationLayers component leaves no pose behind either (1e-6)
- something was drawn

What they prove:

- **"the mask from "Torso" picked…"**: `mask_size()` is 6, so "and everything under it"
  followed the parents and stopped at the arms and the head.
- **"the aim layer eased in…"**: `fade_to` arrived at exactly 1 and is no longer fading.
- **"the legs walk"** guards the others: if nothing moved, every comparison would pass
  for the wrong reason. The thighs turned 0.515 rad from rest in the run for this page.
- **"bones under the mask…" and "bones outside the mask…"**: over 275 frames, the upper
  body of copy 1 was the aim alone and its legs the walk alone, to within 0.0001 (the
  run printed 0.000000 for both). A layer at weight 1 replaces, and it leaks nowhere.
- **"a layer at weight 0…"**: copy 3 never differed from copy 2 by a single bit, on any
  frame.
- **"the additive breath…"**: copy 5's torso was turned from copy 1's by up to 0.0694
  rad (4 degrees is 0.0698), about x only: the breath was added to the aim, not put in
  its place.
- **The two about a layer that is gone**: from frame 150 on, on more than a hundred frames,
  the upper bodies of the four copies behind were the walk alone, to within 0.000001. "Walk"
  does not key the head, so a layer that left its last pose would leave the head tipped.

### Ideas to change

The table under [Animation layers](#animation-layers) has more edits to this example.
Others:

| Change | What happens |
|---|---|
| Half an aim on the third copy: `layers.layer(AIM, aim, 0.0, UPPER);` becomes `layers.layer(AIM, aim, 0.5, UPPER);` | The third copy carries its arms half-way between the swing and the aim. 1 check fails: "a layer at weight 0 leaves the base exactly as it is" (it differed on all 300 frames) |
| Let the fourth copy walk too: `player.play(if copy.0 == 3 { aim } else { walk });` becomes `player.play(walk);` | Nothing is left to compare the first copy's upper body with: "bones under the mask follow the layer's animation (1e-4)" fails; the other 9 pass |
| A slot too many: `const BREATHE: usize = 1;` becomes `8` | The game stops in the first frame of `start` with `layer slot 8 is past MAX_LAYERS` (the `assert!` in `AnimationLayers::slot`, `crates/bevy_ps2/src/layers.rs`). No check runs |
| Forget to fade one out: in `take_out`, `layer.fade_to(0.0, 0.0);` becomes `layer.speed = 0.0;` | The copy that should have dropped its arms at once keeps them up, held still: speed 0 stops the layer's clock, not the layer. 1 check fails: "a layer taken out leaves no pose behind: eased out, at once, or stopped (1e-6)" |
| A missing animation: in `make-assets.py`, `("Walk", walk_t, walk)` becomes `("Stride", walk_t, walk)`, then run the script | The game stops with `no animation Walk`: the `panic!` in `start` |

### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](../2d/text.md) | `Text` at `src/lib.rs` line 162 |
| [Animations from Blender](../animation.md#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 178; `.animation` at line 186 |
| [Animation names: the names of NLA tracks](../animation.md#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 186 |
| [Bone names](bones.md#bone-names) | `BoneMask` at `src/lib.rs` line 56; `.entity_named` at line 319 |
| [Animation layers](layers.md) | `AnimationLayers` at `src/lib.rs` line 145; `BoneMask` at line 56; `LayerMode` at line 207 |
| [Assets by name](../assets.md#assets-by-name) | the file `assets/characters/CH_Layered.glb` |
| [Bevy's App and ECS on the console](../bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 114 |
| [Scenes from Blender](../blender/in-the-game.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 125; `SceneId` at line 83 |
| [`CH_<Name>` collections](../blender/names.md#ch_name-collections) | the file `assets/characters/CH_Layered.glb` |
| [Frame counters](../debugging/counters-and-example.md#frame-counters) | `FrameStats` at `src/lib.rs` line 216 |
| [The controller](../input.md#the-controller) | `Gamepad` at `src/lib.rs` line 217; `GamepadButton` at line 228 |
| [Recorded input and games that play by themselves](../input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 220 |
| [3D meshes, a camera and a light](../models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 131; `Camera3d` at line 152 |
| [Checks that run the same everywhere](../testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 411 |
- **Engine types:** [`AnimationLayers`](../reference.md#animationlayers),
  [`AnimationPlayer`](../reference.md#animationplayer),
  [`BoneMask`](../reference.md#bonemask), [`Camera3d`](../reference.md#camera3d),
  [`ClearColor`](../reference.md#clearcolor), [`Color`](../reference.md#color),
  [`Display`](../reference.md#display), [`FrameStats`](../reference.md#framestats),
  [`LayerMode`](../reference.md#layermode), [`Mesh`](../reference.md#mesh),
  [`Mesh3d`](../reference.md#mesh3d), [`Meshes`](../reference.md#meshes),
  [`Ps2Plugin`](../reference.md#ps2plugin), [`SceneId`](../reference.md#sceneid),
  [`Scenes`](../reference.md#scenes), [`Text`](../reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/layers/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](../assets.md)).

### Console status

Passed on a console on 27 December 2026: 10 of 10 checks.

### Files

`examples/layers/src/lib.rs`; `assets/characters/` holds the figure, made by
`make-assets.py`. [The examples' gallery](../gallery.md) runs it in a web page, with its
code beside it.
