# Animation

Animations made in Blender and played in the game: bones and skins, mixing and
cross-fading, events at a frame of an animation, layers, and things attached to a bone.
This chapter has the guide, the names Blender must use, and the examples.

## Animations: the Blender side

With **Animation mode: NLA Tracks**, every NLA track name becomes one animation, and
tracks with the same name on several objects are played together as that one animation.
That is how a character made of separate parts walks: each part has its own action, all
pushed onto tracks called `Walk`.

To make one:

1. Animate the object (or the armature) as usual: this creates an action.
2. In the **Dope Sheet → Action Editor** press **Push Down**: the action becomes a strip
   on a new NLA track.
3. In the **Nonlinear Animation** editor, double-click the track's name and give it the
   animation's name (`Walk`). Do the same for every object that takes part.

![Blender's Nonlinear Animation editor: the objects Body, Leg.L and Leg.R each have two tracks, named Walk and Idle, with one strip each](images/blender/nla-tracks.png)

*A character of three parts in the Nonlinear Animation editor. Each part has a track
called `Walk` and one called `Idle`: the game gets two animations, each moving all
three parts.*

In the game the entity a scene was spawned on (or under) has an `AnimationPlayer`:

```rust
fn start(scenes: Res<Scenes>, mut players: Query<&mut AnimationPlayer, With<Player>>) {
    for mut player in &mut players {
        if let Some(walk) = scenes.animation(player.scene(), "Walk") {
            player.play(walk);     // from the start, repeating
        }
    }
}
```

Good to know:

- Time is in seconds: frames divided by the scene's frame rate (24 in the examples).
- Location, rotation and scale keys are carried over, sampled by the exporter; Bézier
  curves arrive as straight pieces between samples.
- Starting an animation returns the objects it does not move to their rest pose.
  Blender leaves channels that never change out of an export, so an "Idle" need not key
  the arms for them to come down after a "Walk".
- One player plays one animation at a time. For two at once on different objects see
  `AnimationPlayer::clone_for_another_animation` in the [Reference](reference.md#animationplayer);
  for two mixed on the same objects (a cross-fade from walk to run) see
  [`AnimationBlend`](reference.md#animationblend).

### Animation events

An event is a named moment in an animation that the game is told about: the frame a
foot lands, for the footstep sound. Write it as a custom property on an object of the
collection; the armature is the natural place:

| Property | Value | Means |
|---|---|---|
| `Event.Walk.Step` | a list of floats: `[0.25, 0.75]` | "Step" 0.25 s and 0.75 s into the animation "Walk" |
| `Event.Attack.Hit` | a float: `0.4` | "Hit" 0.4 s into "Attack" |

![The Custom Properties panel of an object named Body, with Event.Walk.Step holding the two numbers 0.250 and 0.750](images/blender/properties-event.png)

*Two "Step" events in the animation "Walk", as a property of type Float Array.*

The name is `Event.`, the animation's name (the NLA track's), a dot, the event's name.
Times are in seconds: the frame divided by the scene's frame rate. For a list, make the
property a float array (in the property's settings, Type **Float Array**). The build
says how many events a file has, and warns about one that names an animation the file
does not have. In the game: [`AnimationEvents`](reference.md#animationevents).

Why not pose markers, which is what Blender has for this: its glTF exporter does not
write them (tried with Blender 5.1). Custom properties on an *action* are written only
in the exporter's "Actions" mode, not in the "NLA Tracks" mode this page uses; where
they are written (a file from another tool with `extras` on an animation), each
number or list of numbers there is an event of that name.

## Bones: the Blender side

A mesh with an armature arrives with it: the bones become entities (named as in
Blender) that animations move, and the mesh gets a `Skin`, which bends it once a frame.
Set it up the ordinary way:

1. Add an **Armature** and edit its bones.
2. Parent the mesh to the armature (**Ctrl+P → With Automatic Weights**, or with empty
   groups and paint them yourself): the mesh gets an **Armature** modifier and one
   vertex group per bone.
3. Animate the bones in Pose Mode and push each action down to an NLA track on the
   **armature** object, named as the animation.

What to keep in mind:

- **Two bones per corner.** Blender allows four; the converter keeps the two strongest
  and scales them to add up to one. Paint weights so that no corner needs more. (What
  four would take is in [More for models](#mixing-two-animations).)
- **Hanging something on a bone** (a sword in a hand) is done in the game by the bone's
  name: [`BoneAttachment`](reference.md#boneattachment).
- **Bending costs CPU time**, once per position of the mesh per frame, so keep a boned
  mesh to a few hundred triangles. `CH_Lumen` in `examples/puppet` is 200 triangles on
  5 bones; the flag in `examples/scene` 24 triangles on 4.
- A bent mesh is always shaded smoothly.
- A character made of **separate rigid parts**, each animated as an object, costs no
  bending at all: `CH_Walker` in `examples/scene` is built that way.
- At most 256 bones in an armature and 255 armatures in a file.

## Mixing two animations

An `AnimationPlayer` plays one animation. Put an `AnimationBlend` on the same entity:
the entity the character was spawned under.

```rust
let hero = commands
    .spawn((Hero, AnimationBlend::new(), Transform::default()))
    .id();
scenes.spawn_under(character, hero, &mut commands);
```

**A cross-fade** goes from what plays to another animation over a time. When it is
done, the player plays the new animation alone:

```rust
fn start_running(scenes: Res<Scenes>, mut heroes: Query<(&AnimationPlayer, &mut AnimationBlend)>) {
    for (player, mut blend) in &mut heroes {
        if let Some(run) = scenes.animation(player.scene(), "Run") {
            blend.cross_fade(run, 0.25);    // a quarter of a second
        }
    }
}
```

**A held blend** keeps two animations mixed by a weight you set, every frame if you
like: half walk and half run at half speed.

```rust
// 0 = all "Walk" (the player's animation), 1 = all "Run".
blend.in_step = true;
blend.hold(run, speed_share);
```

`in_step` keeps the second animation as far through its length as the first is through
its own, whatever their lengths, so that both put the same foot down at the same moment.
Author the two so that they start on the same foot. `blend.clear()` stops mixing at once.

Good to know:

- Positions and scales are mixed along a straight line, rotations the shorter way round.
- An object that only one of the two animations moves is mixed with its rest pose.
- Two animations, not more: a fade started during a fade starts from the player's
  animation, not from the mix on screen, so let a fade end (`blend.fading()`) or accept
  the small jump.
- While two are mixed, both are sampled: twice the animation work of one, for that
  character, for that time.
- **Two bones per corner still.** Four were looked at and left out, because they cannot
  be had without slowing down every boned mesh: the file would need a new version with
  four bone numbers and three shares per corner (now two and one), the converter would
  keep four, and the bending loop, which runs on the main CPU for every corner every
  frame, would do up to twice the matrix work per corner or take a branch per corner to
  avoid it. If a game needs it, that is the list.

### Layers: another animation on part of the body

A blend mixes whole poses. To aim while walking, crouching or running without an
animation for each pair, put the aim on the upper body only, over whatever the legs
play. `AnimationLayers` goes on the same entity as the player (beside an
`AnimationBlend` if there is one: the blend's mix is then what the layers go over):

```rust
const UPPER: usize = 0;                                     // the game numbers its layers
const UPPER_BODY: BoneMask = BoneMask::from_bone("spine_02"); // that bone and all under it

let hero = commands
    .spawn((Hero, AnimationLayers::new(), Transform::default()))
    .id();
scenes.spawn_under(character, hero, &mut commands);

// Every frame, if you like: the aim on the upper body at the weight you give.
layers.layer(UPPER, aim, aim_weight, UPPER_BODY);
// Or start it once and let it ease in:
layers.layer(UPPER, aim, 0.0, UPPER_BODY).fade_to(1.0, 0.2);
```

A layer has its own animation, `time`, `speed` and `repeat`, and a `weight` from 0
(nothing: the pose under it, exactly) to 1. `fade_to(weight, seconds)` and
`speed_to(speed, seconds)` ease them along `ease` (`Ease::SmoothStep` unless you set
another); `hold(weight)` sets the weight at once; `in_step` keeps the layer as far
through its animation as the player is through its own. Up to `MAX_LAYERS` (8) layers,
in slots the game numbers; each goes over the result of the slots before it.

**Masks.** A `BoneMask` names bones as they are in Blender, any names:

| Mask | Picks |
|---|---|
| `BoneMask::from_bone("Torso")` | that bone and everything under it |
| `BoneMask::bones(&["UpperArm.L", "LowerArm.L"])` | exactly those |
| `.and_below("Neck")`, `.and_bone("Hips")` | more, with or without what is under it |
| `.except_below("Head")` | takes a bone and what is under it back out |
| `BoneMask::all()` | every object of the scene |

A mask is made without allocating, so it can be a constant or made every frame. It is
matched against the scene once, the first frame the layer plays; `layer.mask_size()`
then says how many bones it picked (0 means a name is wrong). Names made while the game
runs must live as long as the game (`String::leak` once).

**Override or additive.** By default a layer puts its pose in place of what is under
it, on the masked bones; a masked bone its animation does not move stands as in the
file (as with a blend). `.with_mode(LayerMode::Additive)` instead adds what its
animation changes from the rest pose (the pose in the file), times the weight: a breath,
a flinch, a lean that goes on top of whatever plays. Author an additive animation as
the change from the rest pose.

Good to know:

- Layers send no events; the player's and the blend's still do.
- Only bones the player, the blend or a layer moves are written, and only when they
  change, so a still character is not bent again.
- Each layer at a weight above 0 samples one more animation each frame, and its mask
  costs a bit test a bone. Nothing is allocated per frame once every layer has played
  (the lists are kept and reused). **Not run on a console yet**; the cost is inside
  `late_micros`.
- A game without `AnimationLayers` has none of its code; players without it are moved
  as before.
- `examples/layers` shows it: five copies of one figure walking, aiming, both, and
  breathing on top, with the bones compared every frame.

## Events at a frame of an animation

An event is a named moment in an animation: the frame a foot lands. Put
`AnimationEvents` on the player's entity and read the messages:

```rust
commands.entity(hero).insert(AnimationEvents::default());

fn footsteps(scenes: Res<Scenes>, mut audio: ResMut<Audio>, sounds: Res<Sounds>,
             mut events: MessageReader<AnimationEvent>) {
    for event in events.read() {
        if scenes.event_name(event) == "Step" {
            audio.play(sounds.step, 200);
        }
    }
}
```

**From Blender**: a custom property on any object of the collection (the armature is
the natural place), named `Event.<animation>.<name>`, whose value is the time in
seconds, or a list of times:

| Property (on the armature) | Value | Means |
|---|---|---|
| `Event.Walk.Step` | `[0.25, 0.75]` | "Step" a quarter and three quarters of a second into "Walk" |
| `Event.Attack.Hit` | `0.4` | "Hit" 0.4 s into "Attack" |

Seconds are frames divided by the scene's frame rate. Why not Blender's pose markers:
its glTF exporter does not write them. See
[From Blender to the PS2](#animation-events).

**From code**, for files you cannot change or events that depend on the game:

```rust
let walk = scenes.animation(character, "Walk").unwrap();
scenes.add_animation_event(character, walk, 0.25, "Step");
```

Good to know:

- An event is sent each time the animation's time passes it, backwards too, and every
  time round a repeating animation. One at time 0 is sent when the animation starts.
- They arrive at most a frame after the pose that passed them was shown.
- With an `AnimationBlend`, the events are those of whichever animation has more than
  half the weight: a walk fading into a run does not step twice.
- `event.entity` says whose event it is; `scenes.animation_events(scene, animation)`
  lists an animation's events.

## Attaching to a bone

Every bone is an entity that the animations move. A `BoneAttachment` makes its entity a
child of one, found by its Blender name:

```rust
commands.spawn((
    Mesh3d::new(sword, Color(200, 200, 210)),
    // `hero` is the entity the character was spawned under.
    BoneAttachment::new(hero, "Hand.R"),
    // Where the sword is in the hand: relative to the bone.
    Transform::from_xyz(0.0, 0.1, 0.0),
));
```

- The `Transform` is relative to the bone. A bone's own y axis runs along it, from its
  head to its tail.
- It can be spawned before the character: it attaches in the first frame the bone is
  there. If the scene has no object of that name, a line is printed once and the entity
  stays where it is.
- `.in_metres()` keeps the `Transform` in metres when the armature is scaled in
  Blender; without it, what hangs on a scaled armature is scaled too.
- To let go, remove the `ChildOf` (and the `BoneAttachment`); to move it to the other
  hand, insert a new `BoneAttachment`.
- It works for any named object of a scene, not only bones.
- It costs nothing per frame beyond being a child. The world position is ready in
  `GlobalTransform` after `PostUpdate`, like any child's.

## The features of this chapter, one by one

### Animations from Blender

#### What it is

Every NLA track name in a Blender file becomes one animation of the scene: location,
rotation and scale keys of its objects and bones. Tracks with the same name on several
objects play together, which is how a character made of separate parts walks. In the
game an `AnimationPlayer` plays one animation at a time on the scene's entities.

#### Turn it on

Nothing to add: the entity a scene is spawned on (or under) gets an
[`AnimationPlayer`](reference.md#animationplayer). A freshly spawned player plays
nothing; start an animation in a system that looks for `Added<AnimationPlayer>`. The
per-frame work is a job enlisted when the first player appears.

#### Smallest example

```rust
fn start(scenes: Res<Scenes>, mut players: Query<&mut AnimationPlayer, With<Player>>) {
    for mut player in &mut players {
        if let Some(walk) = scenes.animation(player.scene(), "Walk") {
            player.play(walk);     // from the start, repeating
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `time` | 0 | Seconds into the animation |
| `speed` | 1 | 2 is twice as fast, 0 paused, negative backwards |
| `repeat` | `true` | Start over at the end, or stop on the last pose |
| `play(number)` | | Starts an animation from its beginning |
| `stop()` | | Stops animating; objects stay as they are |
| `playing()` | `None` | The number of the animation that plays |
| `scenes.animation(scene, name)` | | The number of the animation with that name |
| `scenes.animation_length(scene, number)` | | Its length in seconds |

#### Blender properties

- [An NLA track's name](#animation-names-the-names-of-nla-tracks): the animation's name.
- [`CH_<Name>` collections](BLENDER.md#ch_name-collections): a character with its animations.
- [`Event.<animation>.<name>`](#the-eventanimationname-property): a named moment in an animation.

#### Example program

- [`puppet`](#the-puppet-example): a fish with three animations, speed and pause.
- [`scene`](examples/scene.md): a character of rigid parts with "Idle" and "Walk",
  and a flag with "Wave".
- [`gallery`](examples/gallery.md): a buoy prop with a "Bob" animation.

#### Used in

Every example in which `AnimationPlayer` or `.animation` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `AnimationPlayer` at `examples/climb/src/lib.rs` line 350; `.animation` at line 469 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `AnimationPlayer` at `examples/extras/src/lib.rs` line 334; `.animation` at line 295 |  |
| [`feet`](ik.md#the-feet-example) | `AnimationPlayer` at `examples/feet/src/lib.rs` line 249; `.animation` at line 304 |  |
| [`gallery`](examples/gallery.md) | `AnimationPlayer` at `examples/gallery/src/lib.rs` line 210 |  |
| [`gleamway`](examples/gleamway.md) | `AnimationPlayer` at `examples/gleamway/src/world.rs` line 591; `.animation` at line 665 |  |
| [`layers`](#the-layers-example) | `AnimationPlayer` at `examples/layers/src/lib.rs` line 162; `.animation` at line 170 |  |
| [`levels`](levels/example.md#the-levels-example) | `AnimationPlayer` at `examples/levels/src/lib.rs` line 326 |  |
| [`puppet`](#the-puppet-example) | `AnimationPlayer` at `examples/puppet/src/lib.rs` line 137; `.animation` at line 181 |  |
| [`scene`](examples/scene.md) | `AnimationPlayer` at `examples/scene/src/lib.rs` line 156; `.animation` at line 163 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2** (`puppet` and `scene` ran there).
- One player plays one animation. For two on different objects use
  `clone_for_another_animation()`; for two mixed on the same objects, a blend.
- Time is in seconds: frames divided by the scene's frame rate.
- Keys are sampled by the exporter: Bézier curves arrive as straight pieces. Shape keys
  are not carried over.
- Starting an animation returns the objects it does not move to their rest pose.

#### Guide and reference

- Guide: [From Blender to the PS2: Animations](#animations-the-blender-side)
- Reference: [`AnimationPlayer`](reference.md#animationplayer),
  [`Scenes`](reference.md#scenes)
- Related features: [Bones and skins](#bones-and-skins),
  [Mixing and cross-fading animations](#mixing-and-cross-fading-animations),
  [Animation events](#animation-events-1), [Animation layers](#animation-layers)

### Bones and skins

#### What it is

A mesh with an armature in Blender arrives with it. Each bone becomes an entity, named
as in Blender, that animations move; the mesh gets a `Skin`, which bends it to its
bones once a frame. Nothing about it is set up in code.

#### Turn it on

Rig the mesh in Blender the ordinary way (an armature, an Armature modifier, a vertex
group per bone) and export the collection. `Scenes::spawn` gives the mesh its
[`Skin`](reference.md#skin). The bending is a job enlisted when the first `Skin`
appears: a game without a boned mesh does not run it.

#### Smallest example

```rust
// The character is loaded and spawned like any scene: the bones and the Skin come
// with it, and the AnimationPlayer on `hero` moves the bones.
let hero = commands.spawn((Hero, Transform::default())).id();
scenes.spawn_under(character, hero, &mut commands);
```

In Blender: parent the mesh to the armature (**Ctrl+P → With Automatic Weights**),
animate the bones in Pose Mode, and push each action down to an NLA track on the
armature.

#### Settings and defaults

There is nothing to set. These are fixed:

| Setting | Default | What it is |
|---|---|---|
| Bones per corner | 2 | Blender allows four; the converter keeps the two strongest and scales them to add up to one |
| Bones in an armature | at most 256 | |
| Armatures in a file | at most 255 | |
| `skin.bone_count()` | | How many bones the mesh follows |
| `skin.bounds()` | `None` before the first frame | The box around the bent mesh this frame, in the mesh's own space |

#### Blender properties

- [A bone's name](#bone-names): the bone's entity carries it as a `Name`.
- [`CH_<Name>` collections](BLENDER.md#ch_name-collections): where a character with bones goes.

#### Example program

- [`puppet`](#the-puppet-example): a fish of 200 triangles bent by five bones.
- [`scene`](examples/scene.md): a flag of 24 triangles on four bones.
- [`extras`](models/billboards-and-copies.md#the-extras-example): the same fish, with a box riding on its fin.

#### Used in

Every example in which `Skin` is found (looked for by `tools/doc-page.py index` in every
example's code, asset scripts and asset files; the words looked for are the ones in this
sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `Skin` at `examples/extras/src/lib.rs` line 427 |  |
| [`puppet`](#the-puppet-example) | `Skin` at `examples/puppet/src/lib.rs` line 196 |  |
| [`scene`](examples/scene.md) | `Skin` at `examples/scene/src/lib.rs` line 255 |  |

#### Cost and limits

- Console status: **run on a real PlayStation 2** (`puppet` and `scene` ran there).
- Bending costs time on the main CPU, once per position of the mesh per frame: keep a
  boned mesh to a few hundred triangles.
- Two bones per corner: paint weights so that no corner needs more.
- A bent mesh is always shaded smoothly.
- A character of separate rigid parts, each animated as an object, costs no bending.

#### Guide and reference

- Guide: [From Blender to the PS2: Bones](#bones-the-blender-side)
- Reference: [`Skin`](reference.md#skin),
  [`AnimationPlayer`](reference.md#animationplayer)
- Related features: [Animations from Blender](#animations-from-blender),
  [Things attached to bones](#things-attached-to-bones), [Feet on the ground](ik.md#feet-on-the-ground-1),
  [Hands on points](ik.md#hands-on-points-1)

### Mixing and cross-fading animations

#### What it is

An `AnimationPlayer` plays one animation. An `AnimationBlend` beside it mixes a second
one in: a cross-fade from walk to run over a quarter of a second, or two animations
held together by a weight the game sets, such as half walk and half run at half speed.

#### Turn it on

Put an [`AnimationBlend`](reference.md#animationblend) on the entity with the
`AnimationPlayer`: the entity the character was spawned under. Its work is a job
enlisted when the first one appears: it costs nothing unless used.

#### Smallest example

```rust
let hero = commands.spawn((Hero, AnimationBlend::new(), Transform::default())).id();
scenes.spawn_under(character, hero, &mut commands);

fn start_running(scenes: Res<Scenes>, mut heroes: Query<(&AnimationPlayer, &mut AnimationBlend)>) {
    for (player, mut blend) in &mut heroes {
        if let Some(run) = scenes.animation(player.scene(), "Run") {
            blend.cross_fade(run, 0.25);    // a quarter of a second
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AnimationBlend::new()` | nothing mixed | The player plays as without it |
| `cross_fade(animation, seconds)` | | Fades the animation in; at the end the player plays it alone |
| `hold(animation, weight)` | | Keeps it mixed in: 0 is the player's animation alone, 1 this one alone |
| `clear()` | | Stops mixing at once |
| `in_step` | `false` | Keep the second animation as far through its length as the first is through its own, so both put the same foot down together |
| `weight` | 0 | The second animation's share of the pose |
| `time`, `speed`, `repeat` | | The second animation's own, as the player's. `speed` is not used while `in_step` is set |
| `fading()` | | Whether a cross-fade is under way |

#### Blender properties

None: this is set in code.

#### Example program

- [`extras`](models/billboards-and-copies.md#the-extras-example): a fish that mixes and cross-fades its animations.

#### Used in

Every example in which `AnimationBlend` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `AnimationBlend` at `examples/extras/src/lib.rs` line 300 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Two animations, not more. A fade started during a fade starts from the player's
  animation, not from the mix on screen: let a fade end or accept the small jump.
- While two are mixed both are sampled: twice the animation work for that character.
- Positions and scales are mixed along a straight line, rotations the shorter way round.
- An object that only one of the two moves is mixed with its rest pose.
- Author the two animations so that they start on the same foot.

#### Guide and reference

- Guide: [More for models: 3. Mixing two animations](#mixing-two-animations)
- Reference: [`AnimationBlend`](reference.md#animationblend),
  [`AnimationPlayer`](reference.md#animationplayer)
- Related features: [Animations from Blender](#animations-from-blender),
  [Animation layers](#animation-layers), [Animation events](#animation-events-1)

### Animation events

#### What it is

An event is a named moment in an animation that the game is told about: the frame a
foot lands, for the footstep sound. Events are written in Blender as a custom property,
or declared in code, and arrive in the game as `AnimationEvent` messages.

#### Turn it on

Put [`AnimationEvents`](reference.md#animationevents) on the entity with the
`AnimationPlayer` and read the messages. The work is a job enlisted when the first
`AnimationEvents` appears: it costs nothing unless used.

#### Smallest example

```rust
commands.entity(hero).insert(AnimationEvents::default());

fn footsteps(scenes: Res<Scenes>, mut audio: ResMut<Audio>, sounds: Res<Sounds>,
             mut events: MessageReader<AnimationEvent>) {
    for event in events.read() {
        if scenes.event_name(event) == "Step" {
            audio.play(sounds.step, 200);
        }
    }
}
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AnimationEvents::default()` | | The component: with it, the entity's animation sends its events |
| `scenes.add_animation_event(scene, animation, time, name)` | | Declares an event in code, `time` seconds into an animation; `false` if there is no such animation |
| `scenes.animation_events(scene, animation)` | | That animation's events in the order of their times: (seconds, name) |
| `scenes.event_name(&event)` | | The name of the event a message is about |
| `event.entity`, `event.scene`, `event.animation`, `event.event` | | Whose event, of which animation, and its number among that animation's events |

#### Blender properties

- [`Event.<animation>.<name>`](#the-eventanimationname-property): the time in seconds, or a list
  of times, on any object of the collection (the armature is the natural place).

#### Example program

- [`extras`](models/billboards-and-copies.md#the-extras-example): a fish with `Event.Swim.Beat` and `Event.Roll.Over`
  on its armature; the beats of its tail are counted.

#### Used in

Every example in which `AnimationEvents` or `AnimationEvent` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `AnimationEvents` at `examples/extras/src/lib.rs` line 301; `AnimationEvent` at line 440 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- An event is sent each time the animation's time passes it, backwards too, and every
  time round a repeating animation. One at time 0 is sent when the animation starts.
- Messages arrive at most a frame after the pose that passed them was shown.
- With an `AnimationBlend`, the events are those of whichever animation has more than
  half the weight. Animation layers send no events.
- Blender's pose markers are not used: its glTF exporter does not write them.

#### Guide and reference

- Guide: [More for models: 4. Animation events](#events-at-a-frame-of-an-animation),
  [From Blender to the PS2: Animation events](#animation-events)
- Reference: [`AnimationEvents`](reference.md#animationevents),
  [`AnimationEvent`](reference.md#animationevent), [`Scenes`](reference.md#scenes)
- Related features: [Animations from Blender](#animations-from-blender),
  [Mixing and cross-fading animations](#mixing-and-cross-fading-animations)

### Animation layers

#### What it is

A layer plays another animation on part of the body, over whatever the player plays:
an aim on the upper body while the legs walk, crouch or run, without an animation for
each pair. A layer has its own time, speed and weight, and a mask that names its bones.
It replaces the pose under it, or adds to it (a breath, a flinch).

#### Turn it on

Put [`AnimationLayers`](reference.md#animationlayers) on the entity with the
`AnimationPlayer` (beside an `AnimationBlend` if there is one). A game without it has
none of its code: it costs nothing unless used.

#### Smallest example

```rust
const UPPER: usize = 0;                                     // the game numbers its layers
const UPPER_BODY: BoneMask = BoneMask::from_bone("spine_02"); // that bone and all under it

let hero = commands.spawn((Hero, AnimationLayers::new(), Transform::default())).id();
scenes.spawn_under(character, hero, &mut commands);

// Start the aim once and let it ease in over 0.2 seconds:
layers.layer(UPPER, aim, 0.0, UPPER_BODY).fade_to(1.0, 0.2);
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `layer(slot, animation, weight, mask)` | | The layer in a slot plays an animation on a mask at a weight; can be called every frame |
| `weight` | 0 | 0 is the pose under it, exactly; 1 is the layer's pose |
| `fade_to(weight, seconds)`, `speed_to(speed, seconds)` | | Ease the weight or the speed there |
| `ease` | `Ease::SmoothStep` | The curve of the fades |
| `mode` | `LayerMode::Override` | `Additive` adds what the animation changes from the rest pose, times the weight |
| `time`, `speed`, `repeat` | `speed` 1, `repeat` `true` | As the player's own |
| `in_step` | `false` | Keep as far through its animation as the player is through its own |
| `BoneMask::from_bone(name)` | | That bone and everything under it |
| `BoneMask::bones(&[names])` | | Exactly those bones |
| `.and_below`, `.and_bone`, `.except_below` | | Add or take out more bones |
| `MAX_LAYERS` | 8 | Layers in one `AnimationLayers` |
| `MASK_NAMES` | 8 | Names in one mask besides a `bones` list |

#### Blender properties

- [A bone's name](#bone-names): masks name bones as they are in Blender.

Layers themselves are set in code.

#### Example program

- [`layers`](#the-layers-example): five copies of one figure walking, aiming, both,
  and breathing on top, with the bones compared every frame.

#### Used in

Every example in which `AnimationLayers`, `Layer`, `BoneMask` or `LayerMode` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`layers`](#the-layers-example) | `AnimationLayers` at `examples/layers/src/lib.rs` line 129; `BoneMask` at line 50; `LayerMode` at line 188 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**.
- Each layer at a weight above 0 samples one more animation a frame; its mask costs a
  bit test a bone. Nothing is allocated per frame once every layer has played.
- Layers send no animation events.
- A mask is matched against the scene once; `mask_size()` of 0 means a name is wrong.
- Mask names made while the game runs must live as long as the game.

#### Guide and reference

- Guide: [More for models: Layers](#layers-another-animation-on-part-of-the-body)
- Reference: [`AnimationLayers`](reference.md#animationlayers),
  [`Layer`](reference.md#layer), [`BoneMask`](reference.md#bonemask),
  [`LayerMode`](reference.md#layermode)
- Related features: [Mixing and cross-fading animations](#mixing-and-cross-fading-animations),
  [Bones and skins](#bones-and-skins), [Tweens](time.md#tweens)

### Things attached to bones

#### What it is

Every bone of a character from Blender is an entity that the animations move. A
`BoneAttachment` makes its own entity a child of one of them, found by its Blender name:
a sword in a hand, a hat on a head, a lantern on a belt.

#### Turn it on

Put a [`BoneAttachment`](reference.md#boneattachment) on the entity to attach. Its
work is a job enlisted when the first one appears: a game without one has no code for it.

#### Smallest example

```rust
commands.spawn((
    Mesh3d::new(sword, Color(200, 200, 210)),
    // `hero` is the entity the character was spawned under.
    BoneAttachment::new(hero, "Hand.R"),
    // Where the sword is in the hand: relative to the bone.
    Transform::from_xyz(0.0, 0.1, 0.0),
));
```

#### Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `BoneAttachment::new(root, bone)` | | `root` is the entity the scene was spawned on or under; `bone` the name in Blender |
| `in_metres` (`.in_metres()`) | `false` | Keep the `Transform` in metres even if the armature is scaled in Blender; without it, what hangs on a scaled armature is scaled too |
| `Transform` | | Relative to the bone, whose own y axis runs along it, from its head to its tail |
| `bone_entity()` | `None` until attached | The bone's entity |

To let go, remove the `ChildOf` and the `BoneAttachment`; to move the thing to the other
hand, insert a new `BoneAttachment`.

#### Blender properties

- [Bone names](#bone-names): the bone is found by the name it has in
  Blender, such as `Hand.R`. Nothing else is set there.

#### Example program

- [`extras`](models/billboards-and-copies.md#the-extras-example): a box that rides on a fish's fin while the fish
  mixes its animations.

#### Used in

Every example in which `BoneAttachment` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `BoneAttachment` at `examples/extras/src/lib.rs` line 310 |  |

#### Cost and limits

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and in a browser.
- It costs nothing per frame beyond being a child: after the first frame it is an
  ordinary child of the bone.
- It can be spawned before the character: it attaches in the first frame the bone is
  there. If the scene has no object of that name, one line is printed
  (`BoneAttachment: no object called "..."`) and the entity stays where it is.
- It works for any named object of a scene, not only bones.
- The world position is ready in `GlobalTransform` after `PostUpdate`, like any child's.

#### Guide and reference

- Guide: [More for models: 5. Attaching to a bone](#attaching-to-a-bone),
  [From Blender to the PS2: Bones](#bones-the-blender-side)
- Reference: [`BoneAttachment`](reference.md#boneattachment),
  [`Skin`](reference.md#skin), [`Scenes`](reference.md#scenes)
- Related features: [Bones and skins](#bones-and-skins),
  [Animations from Blender](#animations-from-blender), [Hands on points](ik.md#hands-on-points-1)

## The Blender properties and names of this chapter

### Animation names: the names of NLA tracks

#### What it does

Every NLA track name becomes one animation of the exported collection. Tracks with the
same name on several objects are played together as that one animation: that is how a
character made of separate parts walks.

#### Where to put it in Blender

It is the name of a **track** in the Nonlinear Animation editor. Animate the object or
the armature, press **Push Down** in the Dope Sheet's Action Editor, then double-click
the new track's name and type the animation's name. The collection's exporter must have
**Animation mode: NLA Tracks**.

![Blender's Nonlinear Animation editor: the objects Body, Leg.L and Leg.R each have two tracks, named Walk and Idle, with one strip each](images/blender/nla-tracks.png)

#### Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included: `Walk`, `Idle` |
| Default | An action that was never pushed down to a track is not an animation of its own |

#### What it becomes in the game

A number the game asks for by the name, `scenes.animation(scene, "<name>")`, and plays
with the [`AnimationPlayer`](reference.md#animationplayer) on the scene's root. See
[Animations from Blender](#animations-from-blender) and
[Mixing and cross-fading animations](#mixing-and-cross-fading-animations).

#### Example

In Blender, on each of `Body`, `Leg.L` and `Leg.R`:

```text
track "Walk"      track "Idle"
```

In Rust:

```rust
if let Some(walk) = scenes.animation(player.scene(), "Walk") {
    player.play(walk);     // from the start, repeating
}
```

#### Shown by

- [`scene`](examples/scene.md): `Idle` and `Walk` on `CH_Walker`, `Wave` on the flag,
  `Bob` on the lantern.
- [`puppet`](#the-puppet-example) and [`extras`](models/billboards-and-copies.md#the-extras-example): `Idle`, `Swim`
  and `Roll` on `CH_Lumen`.
- [`gallery`](examples/gallery.md): `Bob` on `PROP_Buoy`.
- [`levels`](levels/example.md#the-levels-example) and [`gleamway`](examples/gleamway.md): `Idle` and
  `Walk`.
- [`climb`](climbing/climb.md#the-climb-example) and [`feet`](ik.md#the-feet-example): `Stand` and `March`;
  [`layers`](#the-layers-example): `Walk`, `Aim` and `Breathe`. Their files are written
  by scripts, with the names an export would have.

#### Used in

Every example in which `.animation` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `.animation` at `examples/climb/src/lib.rs` line 469 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `.animation` at `examples/extras/src/lib.rs` line 295 |  |
| [`feet`](ik.md#the-feet-example) | `.animation` at `examples/feet/src/lib.rs` line 304 |  |
| [`gleamway`](examples/gleamway.md) | `.animation` at `examples/gleamway/src/world.rs` line 665 |  |
| [`layers`](#the-layers-example) | `.animation` at `examples/layers/src/lib.rs` line 170 |  |
| [`puppet`](#the-puppet-example) | `.animation` at `examples/puppet/src/lib.rs` line 181 |  |
| [`scene`](examples/scene.md) | `.animation` at `examples/scene/src/lib.rs` line 163 |  |

#### Limits and messages

- The name is the *track's*, not the action's.
- Time is in seconds: frames divided by the scene's frame rate.
- `note: animation 'X': shape keys left out`: shape keys are not carried over.
- `note: animation 'X': curves are played as straight lines`: cubic spline keys were
  flattened.
- `gltf2scene: animation 'X' has more than 65535 keys on one object` stops the build.
- An [`Event.<animation>.<name>`](#the-eventanimationname-property) property names its animation by this name.
- The guide: [Animations](#animations-the-blender-side).

### Bone names

#### What it does

Each bone of an armature becomes an entity with the bone's name. The game uses the
name to hang something on the bone, to say which part of the body an animation layer
moves, or to find the bone for feet and hands.

#### Where to put it in Blender

It is the name of a **bone** of an armature (Edit Mode or Pose Mode, the Bone tab). The
armature must be in the exported collection with its mesh.

#### Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included: `Hand.R`, `Torso` |
| Default | Blender names new bones `Bone`, `Bone.001`: rename the ones the game asks for |

#### What it becomes in the game

Bevy's `Name` on the bone's entity. It is what
[`BoneAttachment::new(character, "<name>")`](reference.md#boneattachment) and
[`BoneMask::from_bone("<name>")`](reference.md#bonemask) look for, and what
`scenes.entity_named(player, "<name>")` finds. See
[Bones and skins](#bones-and-skins),
[Things attached to bones](#things-attached-to-bones) and
[Animation layers](#animation-layers).

#### Example

In Blender, a bone of the armature `LumenRig` named:

```text
Fin
```

In Rust, a thing that rides it (from `examples/extras`):

```rust
BoneAttachment::new(puppet, "Fin"),
```

#### Shown by

- [`extras`](models/billboards-and-copies.md#the-extras-example): `BoneAttachment::new(puppet, "Fin")` hangs a mesh on
  the fish's `Fin` bone.
- [`layers`](#the-layers-example): `BoneMask::from_bone("Torso")` plays an animation on
  the torso and all under it.
- [`climb`](climbing/climb.md#the-climb-example) and [`feet`](ik.md#the-feet-example): the hands' and legs'
  bones are found by name with `scenes.entity_named`.
- [`puppet`](#the-puppet-example) and [`scene`](examples/scene.md): boned meshes (the
  fish, the flag) whose bones arrive by name.

#### Used in

Every example in which `BoneAttachment`, `BoneMask` or `.entity_named` is found (looked
for by `tools/doc-page.py index` in every example's code, asset scripts and asset files;
the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](climbing/climb.md#the-climb-example) | `.entity_named` at `examples/climb/src/lib.rs` line 544 |  |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `BoneAttachment` at `examples/extras/src/lib.rs` line 310 |  |
| [`feet`](ik.md#the-feet-example) | `.entity_named` at `examples/feet/src/lib.rs` line 349 |  |
| [`layers`](#the-layers-example) | `BoneMask` at `examples/layers/src/lib.rs` line 50; `.entity_named` at line 258 |  |
| [`levels`](levels/example.md#the-levels-example) | `.entity_named` at `examples/levels/src/lib.rs` line 384 |  |

#### Limits and messages

- At most 256 bones in an armature and 255 armatures in a file:
  `gltf2scene: mesh 'X': more than 256 bones in one armature` and
  `gltf2scene: more than 255 armatures in one file` stop the build.
- `gltf2scene: armature 'X': a bone is outside the exported scene` stops the build: move
  the armature into the collection.
- Two bones per corner: the converter keeps the two strongest weights.
- A name is at most 255 bytes.
- The guide: [Bones](#bones-the-blender-side) and
  [Attaching to a bone](#attaching-to-a-bone).

### The `Event.<animation>.<name>` property

#### What it does

Names a moment in an animation that the game is told about: the frame a foot lands,
for the footstep sound; the frame a sword connects. The game hears of it each time the
animation plays through that moment.

#### Where to put it in Blender

On any **object** of the collection that has the animation; the armature is the natural
place. Object tab → Custom Properties → New. For several moments, set the property's
type to **Float Array**.

![The Custom Properties panel of an object named Body, with Event.Walk.Step holding the two numbers 0.250 and 0.750](images/blender/properties-event.png)

#### Value and default

| | |
|---|---|
| Name | `Event.`, the animation's name (its [NLA track's](#animation-names-the-names-of-nla-tracks)), a dot, the event's name: `Event.Walk.Step` |
| Value | A number, or a list of numbers: seconds into the animation (the frame divided by the scene's frame rate) |
| Default | Not there: the animation has no events |

#### What it becomes in the game

An event of that animation in the scene file. It is not kept in the object's
`Properties`. An entity with [`AnimationEvents`](reference.md#animationevents)
beside its animation player gets an [`AnimationEvent`](reference.md#animationevent)
message each time. See [Animation events](#animation-events-1).

#### Example

In Blender, on the armature:

```text
Event.Walk.Step = [0.25, 0.75]
Event.Attack.Hit = 0.4
```

In Rust:

```rust
commands.entity(hero).insert(AnimationEvents::default());

for event in events.read() {
    if scenes.event_name(event) == "Step" {
        audio.play(sounds.step, 200);
    }
}
```

#### Shown by

- [`extras`](models/billboards-and-copies.md#the-extras-example): the armature `LumenRig` of `CH_Lumen` has
  `Event.Swim.Beat` = `[0.25, 0.75]` and `Event.Roll.Over` = `0.75`; the example reads the
  messages and checks that they arrive.

#### Used in

Every example in which `"Event.` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `"Event.` in `examples/extras/assets/characters/CH_Lumen.glb` |  |

#### Limits and messages

- Console status: built for the console, not run on one yet.
- The build's line for the file counts them: `..., 3 animations, 1 armatures, 3 animation
  events, ...`
- `note: events for an animation 'X', which is not in this file, left out`: the name
  between the dots is not an animation of this collection.
- `note: animation 'X': event 'Y' is not a time or a list of times, left out`
- `note: animation 'X': event 'Y' at 2 s is outside the animation (0 to 1 s) and will
  never be sent`
- The animation's name may have dots in it (`Walk.001`); the event's name is what comes
  after the last dot.
- Blender's pose markers are not exported: that is why this is a property.
- The guides: [Animation events in Blender](#animation-events) and
  [in the game](#events-at-a-frame-of-an-animation).

## The examples of this chapter

### The `puppet` example

#### What it shows

A character on bones: a lantern fish bent by a five-bone armature from Blender, with three
animations to switch between, faster, slower, backwards and paused.

#### Picture

![The example puppet on screen](images/examples/puppet.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc puppet --run` |
| In a browser | `./x web puppet --run` |
| On a console | `./x ps2 puppet --release --run` |
| Its checks | `./x pc puppet --test`, `./x web puppet --test`, `./x ps2 puppet --release --test` |

#### Controls

D-pad left and right: the previous and the next animation. D-pad up and down: faster and
slower; down past zero plays backwards. Cross: pause and resume. Left stick: turn the
fish. In a test and on a console a script plays the first seconds.

#### What it checks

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

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 120 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 98; `SceneId` at line 55 |
| [`LVL_<Name>` collections](BLENDER.md#lvl_name-collections) | the file `assets/levels/LVL_Tank.glb` |
| [`CH_<Name>` collections](BLENDER.md#ch_name-collections) | the file `assets/characters/CH_Lumen.glb` |
| [Animations from Blender](#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 137; `.animation` at line 181 |
| [Bones and skins](#bones-and-skins) | `Skin` at `src/lib.rs` line 196 |
| [Animation names: the names of NLA tracks](#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 181 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Lumen.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 88 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 132 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 135; `GamepadButton` at line 154 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 144 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 258 |
- **Engine types:** [`AnimationPlayer`](reference.md#animationplayer),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`Meshes`](reference.md#meshes), [`Ps2Plugin`](reference.md#ps2plugin),
  [`SceneId`](reference.md#sceneid), [`Scenes`](reference.md#scenes),
  [`Skin`](reference.md#skin), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`, `ps2-gs`.
- **Assets:** 2 files in `examples/puppet/assets/`, exported from `art/Lumen.blend` ([From
  Blender to the PS2](BLENDER.md)). The build converts them ([Assets and file
  names](assets.md)).

#### Console status

Passed on a real PlayStation 2.

#### Files

`examples/puppet/src/lib.rs`; `assets/` holds the fish and its tank; `art/Lumen.blend` is
the source.

#### See also

- Guide: [Bones](#bones-the-blender-side)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.

### The `layers` example

#### What it shows

Animation layers: five copies of one figure. The legs walk while a layer holds an aim on
the upper body; beside it walking alone, a layer at weight 0, the aim alone, and a breath
added on top.

#### Picture

![The example layers on screen](images/examples/layers.png)

#### Run it

| Where | Command |
|---|---|
| In a window on a PC | `./x pc layers --run` |
| In a browser | `./x web layers --run` |
| On a console | `./x ps2 layers --release --run` |
| Its checks | `./x pc layers --test`, `./x web layers --test`, `./x ps2 layers --release --test` |

#### Controls

Cross: ease the first copy's aim layer out, or in again. Square: the fifth copy's
breathing off or on.

#### What it checks

8 checks (`./x pc layers --test`); the program prints each with `ok` or `FAIL`:

- the mask from "Torso" picked the torso, the head and the four arm bones
- the aim layer eased in and holds at weight 1
- the legs walk (more than 0.3 rad from rest)
- bones under the mask follow the layer's animation (1e-4)
- bones outside the mask follow the base (1e-4)
- a layer at weight 0 leaves the base exactly as it is
- the additive breath turns the torso up to 4 degrees, about its x axis only
- something was drawn

#### Uses

| Feature or property | Where in this example |
|---|---|
| [Text](2d/text.md) | `Text` at `src/lib.rs` line 146 |
| [Scenes from Blender](BLENDER.md#scenes-from-blender) | `Scenes` at `src/lib.rs` line 111; `SceneId` at line 74 |
| [`CH_<Name>` collections](BLENDER.md#ch_name-collections) | the file `assets/characters/CH_Layered.glb` |
| [Animations from Blender](#animations-from-blender) | `AnimationPlayer` at `src/lib.rs` line 162; `.animation` at line 170 |
| [Animation layers](#animation-layers) | `AnimationLayers` at `src/lib.rs` line 129; `BoneMask` at line 50; `LayerMode` at line 188 |
| [Animation names: the names of NLA tracks](#animation-names-the-names-of-nla-tracks) | `.animation` at `src/lib.rs` line 170 |
| [Bone names](#bone-names) | `BoneMask` at `src/lib.rs` line 50; `.entity_named` at line 258 |
| [Assets by name](assets.md#assets-by-name) | the file `assets/characters/CH_Layered.glb` |
| [Bevy's App and ECS on the console](bevy-in-brief.md#bevys-app-and-ecs-on-the-console) | `Ps2Plugin` at `src/lib.rs` line 100 |
| [Frame counters](debugging.md#frame-counters) | `FrameStats` at `src/lib.rs` line 197 |
| [The controller](input.md#the-controller) | `Gamepad` at `src/lib.rs` line 198; `GamepadButton` at line 209 |
| [Recorded input and games that play by themselves](input/more.md#recorded-input-and-games-that-play-by-themselves) | `self_play` at `src/lib.rs` line 201 |
| [3D meshes, a camera and a light](models.md#3d-meshes-a-camera-and-a-light) | `Mesh3d` at `src/lib.rs` line 117; `Camera3d` at line 136 |
| [Checks that run the same everywhere](testing.md#checks-that-run-the-same-everywhere) | `Checks` at `src/lib.rs` line 337 |
- **Engine types:** [`AnimationLayers`](reference.md#animationlayers),
  [`AnimationPlayer`](reference.md#animationplayer),
  [`BoneMask`](reference.md#bonemask), [`Camera3d`](reference.md#camera3d),
  [`ClearColor`](reference.md#clearcolor), [`Color`](reference.md#color),
  [`Display`](reference.md#display), [`FrameStats`](reference.md#framestats),
  [`LayerMode`](reference.md#layermode), [`Mesh`](reference.md#mesh),
  [`Mesh3d`](reference.md#mesh3d), [`Meshes`](reference.md#meshes),
  [`Ps2Plugin`](reference.md#ps2plugin), [`SceneId`](reference.md#sceneid),
  [`Scenes`](reference.md#scenes), [`Text`](reference.md#text). Crates under them:
  `ps2-rt`.
- **Assets:** 1 file in `examples/layers/assets/`, made by `make-assets.py` (run it again
  to change them). The build converts them ([Assets and file names](assets.md)).

#### Console status

Not run on a console yet.

#### Files

`examples/layers/src/lib.rs`; `assets/characters/` holds the figure, made by
`make-assets.py`.

#### See also

- Guide: [Layers: another animation on part of the
  body](#layers-another-animation-on-part-of-the-body)
- [The examples' gallery](gallery.md) runs it in a web page, with its code beside it.
