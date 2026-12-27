# Animation

An animation is a recording of how things move over time: a lantern bobbing, a flag
waving, a character walking. You make it in Blender, the build carries it into the game,
and in the game one component plays it. A character is usually one mesh (its skin) on a
skeleton of **bones**: the animation moves the bones, and the engine bends the mesh after
them once a frame.

On top of plain playing there are four more things a game with characters wants, each
one component that costs nothing until it is used: mixing two animations (walk becomes
run without a jump), being told about a moment in an animation (the frame a foot lands),
a second animation on part of the body (aim with the arms while the legs walk), and
hanging a thing on a bone (a sword in a hand).

![A blue-green lantern fish above sand and rocks, its tail bent to one side; the name ROLL is written above it](images/examples/puppet.png)
*`examples/puppet`: one mesh of 200 triangles bent by five bones, playing "Roll".*

```sh
./x pc puppet --run     # or: ./x web puppet --run, ./x ps2 puppet --release --run
```

## In this chapter

| Want | Use | Part |
|---|---|---|
| Play what was animated in Blender | [`AnimationPlayer`](reference.md#animationplayer), which every spawned scene has | [Animations from Blender](#animations-from-blender), and the rule for [their names](#animation-names-the-names-of-nla-tracks) |
| A character whose mesh bends | An armature in Blender; the mesh gets a [`Skin`](reference.md#skin) | [Bones and skins](animation/bones.md#bones-and-skins), and the rule for [bone names](animation/bones.md#bone-names) |
| See all of that run | | [The `puppet` example](animation/bones.md#the-puppet-example) |
| Walk that becomes run without a jump | [`AnimationBlend`](reference.md#animationblend) | [Mixing and cross-fading animations](animation/mixing-and-events.md#mixing-and-cross-fading-animations) |
| A sound when the foot lands | [`AnimationEvents`](reference.md#animationevents) | [Animation events](animation/mixing-and-events.md#animation-events), written in Blender with [the `Event` property](animation/mixing-and-events.md#the-eventanimationname-property) |
| A sword in a hand | [`BoneAttachment`](reference.md#boneattachment) | [Things attached to bones](animation/mixing-and-events.md#things-attached-to-bones) |
| Aim with the arms while the legs walk | [`AnimationLayers`](reference.md#animationlayers) | [Animation layers](animation/layers.md#animation-layers) and [the `layers` example](animation/layers.md#the-layers-example) |
| The right animation for what the character is doing, without a system that plays it | [`AnimateByState`](reference.md#animatebystate) | [Animation from a state machine](animation/states.md#animation-from-a-state-machine) |
| An animation whose moment the game sets: a door by a wheel | `StateClip::driven()` | [A clip whose time the game sets](animation/states.md#a-clip-whose-time-the-game-sets-driven) |
| A figure that falls down stairs by itself | [`Ragdoll`](reference.md#ragdoll) | [Ragdolls, chains and nets](collision/ragdolls.md) |

Feet that stand on uneven ground and hands that reach a point are worked out after the
animations, from the same bones: they have a chapter of their own,
[Feet on the ground, hands on points](ik.md). Flat pictures that flip through frames
(a flame, a coin) are not this: see
[Sprite sheets and animation](2d/sheets-and-tiles.md#sprite-sheets-and-animation).

## Animations from Blender

Whatever you key in Blender (location, rotation, scale, of objects or of bones) arrives
in the game as named animations of the file it was exported in. The entity a scene is
spawned on or under gets an [`AnimationPlayer`](reference.md#animationplayer), and the
player plays one of those animations at a time on the scene's entities. There is nothing
to switch on: the engine's work for it starts when the first player appears.

### Start an animation

A new player plays nothing. Start an animation in a system that looks for players that
have just appeared; this is how `examples/scene` starts its lanterns and its character:

From `examples/scene/src/lib.rs`, lines 154-167:

```rust
fn start_props(
    scenes: Res<Scenes>,
    mut fresh: Query<(&mut AnimationPlayer, Has<PropSpawn>, Has<Player>), Added<AnimationPlayer>>,
) {
    for (mut player, is_prop, is_player) in &mut fresh {
        let scene = player.scene();
        if is_prop && scenes.animations(scene).next().is_some() {
            player.play(0);
        }
        if is_player && let Some(idle) = scenes.animation(scene, "Idle") {
            player.play(idle);
        }
    }
}
```

- `Added<AnimationPlayer>` picks the players made since this system last ran, so each
  player is seen once, soon after its scene was spawned.
- `player.scene()` is the file the player's entities came from, as a `SceneId`.
  [`Scenes`](reference.md#scenes) is the resource that holds every loaded file.
- Animations are started **by number**; `scenes.animation(scene, "Idle")` looks the
  number up **by name** and gives `None` when the file has no animation of that name.
  `scenes.animations(scene)` lists the names in file order, so `player.play(0)` is
  "the first one, whatever it is called": good enough for a prop that has only one.
- `play` starts from the beginning, repeating. Everything goes back to how it stands in
  the file first (its **rest pose**), then the animation moves what it moves.

The animations are posed once a frame after `Update`, before the engine works out where
children are in the world: an animation started in `Update` shows in that same frame.

### Switching between animations

`play` starts over every time it is called, so call it when the wish changes, not every
frame. `examples/scene` remembers whether the character was walking:

From `examples/scene/src/lib.rs`, lines 200-207:

```rust
    let moving = stick.length_squared() >= 0.04;
    if moving != player.walking {
        player.walking = moving;
        let clip = if moving { "Walk" } else { "Idle" };
        if let Some(clip) = scenes.animation(animation.scene(), clip) {
            animation.play(clip);
        }
    }
```

`examples/climb` asks the player what it plays instead, which needs no field of its own:

From `examples/climb/src/lib.rs`, lines 469-473:

```rust
    if let Some(number) = scenes.animation(level.figure, name)
        && player.playing() != Some(number)
    {
        player.play(number);
    }
```

Either way the switch is a jump from one pose to the other. For a soft change see
[Mixing and cross-fading animations](animation/mixing-and-events.md#mixing-and-cross-fading-animations).

Speed, pausing and playing backwards are fields of the player:
[the `puppet` example](animation/bones.md#the-puppet-example) sets `player.speed` from the controller.

### In Blender: tracks become animations

The collection's exporter must have **Animation mode: NLA Tracks**
([Setting up the exporters](BLENDER.md#setting-up-the-exporters-step-by-step)). Then
every NLA track name becomes one animation, and tracks with the same name on several
objects play together as that one animation. That is how a character made of separate
parts walks: each part has its own action, all pushed onto tracks called `Walk`.

1. Animate the object (or the armature) as usual: this creates an action.
2. In the **Dope Sheet → Action Editor** press **Push Down**: the action becomes a strip
   on a new NLA track.
3. In the **Nonlinear Animation** editor, double-click the track's name and give it the
   animation's name (`Walk`). Do the same for every object that takes part.

![Blender's Nonlinear Animation editor: the objects Body, Leg.L and Leg.R each have two tracks, named Walk and Idle, with one strip each](images/blender/nla-tracks.png)
*A character of three parts in the Nonlinear Animation editor. Each part has a track
called `Walk` and one called `Idle`: the game gets two animations, each moving all
three parts.*

What arrives and what does not:

- Time is in seconds: frames divided by the scene's frame rate (24 in the examples).
- Location, rotation and scale keys are carried over, sampled by the exporter. Bézier
  curves arrive as straight pieces between samples; keys the exporter writes as steps
  stay steps.
- Shape keys are not carried over (the build says `shape keys left out`).
- Blender leaves channels that never change out of an export. Because `play` returns
  everything to its rest pose first, an "Idle" need not key the arms for them to come
  down after a "Walk".

### Settings and defaults

| Member | Default | What it is |
|---|---|---|
| `time` | 0 | Seconds into the animation; you may set it |
| `speed` | 1 | 2 is twice as fast, 0 paused, negative backwards |
| `repeat` | `true` | Start over at the end, or (`false`) stop on the last pose |
| `play(number)` | | Starts an animation from its beginning |
| `stop()` | | Stops animating; objects stay as they are |
| `playing()` | `None` | The number of the animation that plays |
| `scene()` | | The `SceneId` of the file the entities came from |
| `scenes.animation(scene, name)` | | The number of the animation with that name, or `None` |
| `scenes.animations(scene)` | | The names, in file order |
| `scenes.animation_length(scene, number)` | | Its length in seconds (0 if there is none) |

One player plays one animation. Two at once **on different objects** (a door that opens
while a fan turns, in one file) take a second player:
`player.clone_for_another_animation()` gives one for the same entities, to put on
another entity. No example does this yet. Two **on the same objects** are a
[blend](animation/mixing-and-events.md#mixing-and-cross-fading-animations) or a [layer](animation/layers.md#animation-layers).

### Try changing

Each row is one change to `examples/puppet/src/lib.rs`, run with
`./x pc puppet --test`; put the file back with `git checkout examples/puppet`. As it
stands all 10 checks pass.

| Change | What you see | What the checks report |
|---|---|---|
| Ask for a name the file does not have: `scenes.animation(stage.fish, &stage.animations[stage.current])` becomes `scenes.animation(stage.fish, "Jump")` | The fish hangs still in its rest pose. `animation` gives `None`, so `play` is never called; nothing is printed | 5 fail: "the script played all three", "swimming bends the mesh further than idling", "rolling turns the whole fish about its spine", "speed 0 holds the pose", "and it moves on afterwards" |
| Call `play` every frame: `if let Some(step) = step {` becomes `{ let step = step.unwrap_or(0);` | The name on top still changes, but the fish is frozen in the first pose of each animation: every call starts over | 4 fail: the first four of the row above |
| Twice the speed: `speed: 1.0,` becomes `speed: 2.0,` in `setup` | Everything twice as fast from the first frame; the bottom line says `SPEED 2.00` | 1 fails: "and it moves on afterwards", which wants the speed back at 1. The fish bends exactly as far as before |
| Backwards: `speed: -1.0,` | Each animation runs from its end to its start, and the time in the bottom line counts down | The same 1 fails |
| Play once: `player.play(number);` becomes `player.play(number).repeat = false;` | While the script plays, nothing: it changes animation before any ends. Afterwards an animation you choose plays through once and holds its last pose (`advance` in `crates/bevy_ps2/src/scene.rs`) | All 10 still pass |
| Stop where the script pauses: `130 => stage.paused = true,` becomes `130 => player.stop(),` | From frame 130 the fish holds its pose for good, and the bottom line shows a length of 0.0: `playing()` is `None`. The speed is still 1 | 1 fails: "and it moves on afterwards". "speed 0 holds the pose" passes: a stopped player's time stands still too |

### Common mistakes

- **Nothing moves.** A new player plays nothing: call `play` once, in a system with
  `Added<AnimationPlayer>`. Or the name is not in the file: `scenes.animation` gave
  `None` (print `scenes.animations(scene)` to see what the file has).
- **The character is frozen in its first pose.** `play` is called every frame, and every
  call starts over. Call it only when the animation changes (the two ways above).
- **Parts stay where the last animation left them.** They do not: `play` returns every
  object to its rest pose. If a part must stay, key it in the new animation too.
- **An action made in Blender is missing in the game.** It was never pushed down to an
  NLA track, or the exporter is not in **NLA Tracks** mode.
- **The movement is right in Blender and stiff in the game.** Curves arrive as straight
  pieces between the exporter's samples; with sampling off and few keys, that shows.

### Used in

Every example in which `AnimationPlayer` or `.animation` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `AnimationPlayer` at `examples/city/src/kinds/pedestrian.rs` line 114; `.animation` at line 118 | The pedestrians' walk |
| [`climb`](climbing/climb.md#the-climb-example) | `AnimationPlayer` at `examples/climb/src/lib.rs` line 350; `.animation` at line 469 | Plays "March" while the figure walks and "Stand" otherwise, switching only when `playing()` differs |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `AnimationPlayer` at `examples/draw-distance/src/lib.rs` line 397; `.animation` at line 400 | A reed that sways while it is not drawn |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `AnimationPlayer` at `examples/extras/src/lib.rs` line 334; `.animation` at line 295 | A script plays the fish's "Idle" and "Swim", and mixes them with an `AnimationBlend` |
| [`feet`](ik.md#the-feet-example) | `AnimationPlayer` at `examples/feet/src/lib.rs` line 249; `.animation` at line 304 | "March" or "Stand" under the foot IK, which corrects the legs afterwards |
| [`gallery`](examples/gallery.md) | `AnimationPlayer` at `examples/gallery/src/lib.rs` line 210 | Every prop that has an animation plays its first one (`player.play(0)`) |
| [`gleamway`](examples/gleamway.md) | `AnimationPlayer` at `examples/gleamway/src/world.rs` line 608; `.animation` at line 681 | "Walk" while the player moves, "Idle" when it stands |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `AnimationPlayer` at `examples/hitboxes/src/lib.rs` line 254; `.animation` at line 290 | The fencer's cut |
| [`layers`](animation/layers.md#the-layers-example) | `AnimationPlayer` at `examples/layers/src/lib.rs` line 178; `.animation` at line 186 | Five players started in the same frame, four on "Walk" and one on "Aim" |
| [`levels`](levels/example.md#the-levels-example) | `AnimationPlayer` at `examples/levels/src/lib.rs` line 335 | Not played: the level's player is only asked for the entity of the object "Hut" |
| [`occluders`](occluders.md#the-occluders-example) | `AnimationPlayer` at `examples/occluders/src/lib.rs` line 628; `.animation` at line 633 | A reed that sways behind a block |
| [`playground`](blender/playground.md#the-playground-example) | `AnimationPlayer` at `examples/playground/src/lib.rs` line 241; `.animation` at line 246 | The machine that swings: any figure that arrives has its first animation started |
| [`puppet`](animation/bones.md#the-puppet-example) | `AnimationPlayer` at `examples/puppet/src/lib.rs` line 137; `.animation` at line 181 | The viewer: steps through the fish's three animations, with speed and pause |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `AnimationPlayer` at `examples/ragdoll/src/lib.rs` line 506; `.animation` at line 515 | The standing pose the figure gets up into |
| [`reactions`](hits/reactions.md#the-reactions-example) | `AnimationPlayer` at `examples/reactions/src/lib.rs` line 476; `.animation` at line 480 | A walker whose steps make a sound |
| [`scene`](examples/scene.md) | `AnimationPlayer` at `examples/scene/src/lib.rs` line 156; `.animation` at line 163 | Starts the lanterns' "Bob" and the character's "Idle", then switches "Idle" and "Walk" |
| [`states`](animation/states.md#the-states-example) | `AnimationPlayer` at `examples/states/src/lib.rs` line 531; `.animation` at line 554 | A second figure, played by hand, to compare with the tables |
| [`workflow`](workflow/example.md#the-workflow-example) | `AnimationPlayer` at `examples/workflow/src/lib.rs` line 339; `.animation` at line 608 | Each guard's own player; the checks read which animation it plays |

### What it costs

- Console status: **run on a real PlayStation 2** (`puppet` and `scene` passed their
  checks there).
- Each playing animation is sampled once a frame on the main CPU: two keys found and
  mixed for every position, rotation or scale it moves. The time is inside
  `late_micros` of the [frame counters](debugging/counters-and-example.md#frame-counters); the cure for a
  high number is fewer animated objects and fewer keys.
- A game that spawns no scene has none of this code.
- At most 65,535 keys on one object in one animation; the build stops beyond that.

## Animation names: the names of NLA tracks

The rule that gives an animation its name. It is a naming rule, not a custom property:
there is no value to type, only a name to choose.

### What it does

Every NLA track name becomes one animation of the exported collection. Tracks with the
same name on several objects are played together as that one animation.

### Where to put it in Blender

It is the name of a **track** in the Nonlinear Animation editor (the picture under
[In Blender: tracks become animations](#in-blender-tracks-become-animations) shows two). Animate the object or the armature,
press **Push Down** in the Dope Sheet's Action Editor, then double-click the new track's
name and type the animation's name. The collection's exporter must have
**Animation mode: NLA Tracks**.

### Value and default

| | |
|---|---|
| Value | Any name, spelt exactly, capitals included: `Walk`, `Idle` |
| Default | An action that was never pushed down to a track is not an animation of its own |

### What it becomes in the game

A number the game asks for by the name, `scenes.animation(scene, "<name>")`, and plays
with the `AnimationPlayer` on the scene's root. The numbers follow the order of the
animations in the file; ask by name and you never depend on it.

### Example

In `examples/scene/art`, each of the six parts of `CH_Walker` (`Torso`, `Head`, `Arm.L`,
`Arm.R`, `Leg.L`, `Leg.R`) has two tracks:

```text
track "Idle"      track "Walk"
```

and `examples/scene/assets/characters/CH_Walker.glb` holds two animations, `Idle` and
`Walk`. `examples/layers` writes its file with a script, with the names an export would
have:

From `examples/layers/make-assets.py`, lines 231-231:

```python
    clips = [("Walk", walk_t, walk), ("Aim", aim_t, aim), ("Breathe", breathe_t, breathe)]
```

### The same from code

There is no way to make an animation in code: it always comes from a file. What code
can do is read the names a file has. `examples/puppet` keeps them, to step through:

From `examples/puppet/src/lib.rs`, lines 110-116:

```rust
    commands.insert_resource(Stage {
        fish,
        animations: scenes.animations(fish).map(String::from).collect(),
        current: 0,
        speed: 1.0,
        paused: false,
    });
```

### What the converter and the loader do

1. Blender's exporter writes one glTF animation per track name, with that name.
2. At build time `convert` in `tools/gltf2scene.py` (its part "Animations") writes each
   animation that moves at least one exported object into the scene file: the name, the
   length in seconds, and the keys of every position, rotation and scale it moves.
3. At load time `parse` in `crates/bevy_ps2/src/scene.rs` reads them into the scene.
4. `Scenes::animation` compares your text with those names, letter for letter, each time
   you call it. Nothing is made at spawn: a player holds only the number it plays.

### Try changing

| Change | What happens |
|---|---|
| Ask for a name the file does not have (`"Jump"` in `puppet`) | `None`: nothing plays and nothing is printed. Tried: the first row of the table under [Animations from Blender](#animations-from-blender) |
| Different capitals (`"swim"` for `Swim`) | The same: `Scenes::animation` in `crates/bevy_ps2/src/scene.rs` compares the names exactly |
| The same track name on several objects | One animation that moves them all: `CH_Walker.glb` of `examples/scene` has six parts and two animations |
| An animation that moves nothing of the exported collection (only shape keys, or only objects outside it) | It is not in the scene file at all: `convert` in `tools/gltf2scene.py` writes only animations with at least one position, rotation or scale of an exported object |
| The track renamed, the [`Event.` property](animation/mixing-and-events.md#the-eventanimationname-property) not | The build says `note: events for an animation 'Walk', which is not in this file, left out`, and those events are gone (tried on a copy of `CH_Lumen.glb`) |

### Common mistakes

- **The name of the action, not of the track.** Blender shows both; the game gets the
  track's. An action called `WalkCycle` on a track called `Walk` is "Walk".
- **Different capitals** (`walk` in code, `Walk` in Blender): `None`, and nothing plays.
- **A track renamed on one part only**: the character now has two animations, each
  moving some of its parts.

### Used in

Every example in which `.animation` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`city`](city.md#the-city-example) | `.animation` at `examples/city/src/kinds/pedestrian.rs` line 118 | "Walk", asked for by name |
| [`climb`](climbing/climb.md#the-climb-example) | `.animation` at `examples/climb/src/lib.rs` line 469 | `Stand` and `March`, written by its script |
| [`draw-distance`](draw-distance.md#the-draw-distance-example) | `.animation` at `examples/draw-distance/src/lib.rs` line 400 | "Sway" |
| [`extras`](models/billboards-and-copies.md#the-extras-example) | `.animation` at `examples/extras/src/lib.rs` line 295 | `Idle`, `Swim` and `Roll` on `CH_Lumen` |
| [`feet`](ik.md#the-feet-example) | `.animation` at `examples/feet/src/lib.rs` line 304 | `Stand` and `March`, written by its script |
| [`gleamway`](examples/gleamway.md) | `.animation` at `examples/gleamway/src/world.rs` line 681 | `Idle` and `Walk` on `CH_Walker` |
| [`hitboxes`](hits/hit-areas.md#the-hitboxes-example) | `.animation` at `examples/hitboxes/src/lib.rs` line 290 | "Slash" |
| [`layers`](animation/layers.md#the-layers-example) | `.animation` at `examples/layers/src/lib.rs` line 186 | `Walk`, `Aim` and `Breathe`, written by its script; a missing one stops the game with a message |
| [`occluders`](occluders.md#the-occluders-example) | `.animation` at `examples/occluders/src/lib.rs` line 633 | "Sway" |
| [`playground`](blender/playground.md#the-playground-example) | `.animation` at `examples/playground/src/lib.rs` line 246 | The same: number 0, over and over |
| [`puppet`](animation/bones.md#the-puppet-example) | `.animation` at `examples/puppet/src/lib.rs` line 181 | `Idle`, `Swim` and `Roll` on `CH_Lumen`, listed with `scenes.animations` |
| [`ragdoll`](collision/ragdolls.md#the-ragdoll-example) | `.animation` at `examples/ragdoll/src/lib.rs` line 515 | "Stand" |
| [`reactions`](hits/reactions.md#the-reactions-example) | `.animation` at `examples/reactions/src/lib.rs` line 480 | "Walk" |
| [`scene`](examples/scene.md) | `.animation` at `examples/scene/src/lib.rs` line 163 | `Idle` and `Walk` on `CH_Walker`; `Wave` on the flag and `Bob` on the lantern are played by number |
| [`states`](animation/states.md#the-states-example) | `.animation` at `examples/states/src/lib.rs` line 554 | "Jump", for the length of its driven copy |
| [`workflow`](workflow/example.md#the-workflow-example) | `.animation` at `examples/workflow/src/lib.rs` line 608 | The checks turn the number that plays back into its name |

### Limits and messages

- Time is in seconds: frames divided by the scene's frame rate.
- `note: animation 'X': shape keys left out`: shape keys are not carried over.
- `note: animation 'X': curves are played as straight lines`: cubic spline keys were
  flattened.
- `gltf2scene: animation 'X' has more than 65535 keys on one object` stops the build.
- An [`Event.<animation>.<name>`](animation/mixing-and-events.md#the-eventanimationname-property) property names its
  animation by this name.

## Related chapters

- [Feet on the ground, hands on points](ik.md): inverse kinematics, worked out after
  the animations from the same bones.
- [From Blender to the PS2](BLENDER.md): collections, the exporter and what carries
  over; a character goes in a [`CH_<Name>` collection](blender/names.md#ch_name-collections).
- [Characters](characters.md): moving the entity the animations are played on.
- [Ledges, grabbing and climbing](climbing.md): `examples/climb` plays "Stand" and
  "March" under a climb.
- [Billboards and copies](models/billboards-and-copies.md#the-extras-example): the
  `extras` example, whose fish shows blends, events and an attachment.
- [Time, timers and tweens](time.md): the easing curves a layer's fades use.
- [Animation and characters](optimise/animation.md) in *Optimising for the console*:
  what skinning costs and what could move off the main CPU.
- [Reference](reference.md#animationplayer): every member of the types in this chapter.
