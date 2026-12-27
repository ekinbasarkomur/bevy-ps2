# Mixing animations, events and things held in a hand

Once one animation plays, a game wants more: to pass smoothly from one to another, to
know the frame a foot lands or a sword hits, and to put a thing in a hand. This page
covers mixing and cross-fading, animation events with the `Event` property, and things
attached to bones.

## Mixing and cross-fading animations

An `AnimationPlayer` plays one animation, and `play` jumps from one pose to another. An
[`AnimationBlend`](../reference.md#animationblend) beside the player mixes a second
animation in: **held** at a weight the game sets (half walk and half run at half
speed), or **cross-faded** over a time until it has taken over (walk becomes run without
a jump). It goes on the entity with the player: the one the character was spawned
under. Its work starts when the first one appears; a game without one has none of its
code.

### Hold a mix, or fade across

`examples/extras` gives the fish of `puppet` a blend when it spawns it:

From `examples/extras/src/lib.rs`, lines 297-305:

```rust
    let puppet = commands
        .spawn((
            Puppet,
            AnimationBlend::new(),
            AnimationEvents::default(),
            Transform::from_xyz(0.0, 4.5, -2.0),
        ))
        .id();
    scenes.spawn_under(fish, puppet, &mut commands);
```

`AnimationBlend::new()` mixes nothing yet: the player plays as it would without it.
(`AnimationEvents` is for the [next part](#animation-events).) A script then goes
through all the blend can do, two seconds each. `player` and `blend` come from one
query, `Query<(&mut AnimationPlayer, &mut AnimationBlend), With<Puppet>>`:

From `examples/extras/src/lib.rs`, lines 373-390:

```rust
        match script.step {
            0 => {
                player.play(number("Idle"));
            }
            // Half "Idle", half "Swim", the two kept in step.
            1 => {
                blend.in_step = true;
                blend.hold(number("Swim"), 0.5);
            }
            2 => {
                blend.clear();
                blend.in_step = false;
                player.play(number("Swim"));
            }
            _ => {
                blend.cross_fade(number("Roll"), FADE_SECONDS);
            }
        }
```

- **Step 0** is the player alone, playing "Idle".
- **Step 1, a held blend.** `hold(animation, weight)` mixes the second animation in and
  keeps it there: 0 is the player's animation alone, 1 the second alone. Calling it
  again with the same animation only changes the weight, so a game can call it every
  frame with, say, the character's speed divided by its top speed.
- **`in_step`** keeps the second animation as far through its length as the first is
  through its own, whatever their lengths: "Swim" is one second long and "Idle" two, so
  "Swim" plays at half speed here. For a walk and a run it means both put the same foot
  down at the same moment. Author the two so that they start on the same foot.
- **Step 2** stops mixing at once (`clear`) and plays "Swim" alone.
- **Step 3, a cross-fade.** `cross_fade(animation, seconds)` starts the second animation
  at weight 0 and raises the weight to 1 over the time (`FADE_SECONDS` is half a
  second). When it arrives, the player itself plays the new animation
  (`player.playing()` is "Roll" now, at the time the blend had reached) and nothing is
  mixed any more. Asking again for the animation that is already fading in changes
  nothing, so this too can be called every frame.

How two poses are mixed: positions and scales along a straight line, rotations the
shorter way round. An object that only one of the two animations moves is mixed with
its rest pose. What neither moves is not touched: it stays the game's to move.

### Settings and defaults

| Member | Default | What it is |
|---|---|---|
| `AnimationBlend::new()` | nothing mixed | The player plays as without it |
| `hold(animation, weight)` | | Keeps it mixed in at a weight from 0 to 1 (clamped) |
| `cross_fade(animation, seconds)` | | Fades it in; at the end the player plays it alone |
| `clear()` | | Stops mixing at once |
| `in_step` (or `.in_step()` after `new()`) | `false` | Keep the second animation as far through its length as the first is through its own |
| `weight` | 0 | The second animation's share of the pose; a cross-fade moves it |
| `time`, `speed`, `repeat` | 0, 1, `true` | The second animation's own, as the player's. `speed` is not used while `in_step` is set |
| `animation()` | `None` | The number of the animation mixed in |
| `fading()` | `false` | Whether a cross-fade is under way |

### Try changing

Each row is one change to `examples/extras/src/lib.rs`, run with `./x pc extras --test`;
put the file back with `git checkout examples/extras`. As it stands all 19 checks pass,
and the line that starts `fish:` prints how wide the fish got in the three parts:
0.68 m idling, 0.74 m half and half, 0.91 m swimming.

| Change | What you see | What the checks report |
|---|---|---|
| All of the second animation: `blend.hold(number("Swim"), 0.5);` becomes `blend.hold(number("Swim"), 1.0);` | From 2 to 4 seconds the fish swims fully, at half speed (it is kept in step with the two-second "Idle"); it gets 0.91 m wide, not 0.74 | 3 fail: "half and half bends less than swimming and more than idling", "the two animations are kept in step" (it also asks for weight 0.5) and "events from Blender and from code are sent once each time": past half the weight, the events heard are those of "Swim" (`events 1 6 2`) |
| Not in step: delete the line `blend.in_step = true;` | "Swim" runs at its own speed under the mix: the tail beats twice as often as before, a little less wide (0.73 m) | All 19 still pass. Do not read "the two animations are kept in step" as proof here: it is satisfied by the first frame of the hold, when both animations are at their start |
| A slow fade: `const FADE_SECONDS: f32 = 0.5;` becomes `4.0` | "Roll" comes in so slowly that the fish is still half swimming when the checks run | 2 fail: "a cross-fade ends with the new animation playing alone" (it is still fading), and the events check: only one "Over" was heard, because the first passed while "Roll" had less than half the weight |
| No fade: `blend.cross_fade(number("Roll"), FADE_SECONDS);` becomes `player.play(number("Roll"));` | At 6 seconds the fish snaps from its swimming pose to the start of "Roll" | 1 fails: "a cross-fade ends with the new animation playing alone" (no fade was ever seen) |
| A weight out of range: `blend.hold(number("Swim"), 2.0);` | The same as 1.0: `hold` clamps the weight to 0..1 (`AnimationBlend::hold` in `crates/bevy_ps2/src/animation.rs`) | As the first row (read from the code, not run) |
| A fade of no time: `const FADE_SECONDS: f32 = 0.0;` | As no fade at all to the eye: the time is raised to a thousandth of a second, so "Roll" takes over in the next frame (`AnimationBlend::cross_fade`) | Not run |

### Common mistakes

- **The blend does nothing.** It is on another entity than the `AnimationPlayer`. Both
  must be on the entity given to `spawn_under` (or returned by `spawn`).
- **A small jump at the start of a fade.** A fade started during a fade starts from the
  player's animation, not from the mix on screen: there are two animations, not more.
  Let a fade end (`blend.fading()`) before the next, or accept the jump.
- **The feet slide or stutter in a held blend.** The two animations are not in step:
  set `in_step`, and author both to start on the same foot.
- **After `play`, the new animation is still mixed with the old held one.** The blend
  keeps holding its animation. `clear()` first, as step 2 above does.

### Used in

Every example in which `AnimationBlend` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `AnimationBlend` at `examples/extras/src/lib.rs` line 300 | Holds the fish half "Idle", half "Swim" in step, then cross-fades "Swim" into "Roll"; three checks measure it |
| [`states`](states.md#the-states-example) | `AnimationBlend` at `examples/states/src/lib.rs` line 372 | The cross-fade of the walk, the run and the jump, driven by the tables |

### What it costs

- Console status: **built for the console, not run on one yet**.
- While two are mixed, both are sampled: twice the animation work of one, for that
  character, for that time. With nothing mixed in it costs what a player alone costs.
- Two animations, not more. For a third on part of the body, see
  [Animation layers](layers.md#animation-layers).

## Animation events

An event is a named moment in an animation that the game is told about: the frame a
foot lands, for the footstep sound; the frame a sword connects. Events are written in
Blender as a custom property or declared in code, and arrive in the game as
[`AnimationEvent`](../reference.md#animationevent) messages. Put an
[`AnimationEvents`](../reference.md#animationevents) on the entity with the player, or
nothing is sent: the work starts with the first one, and a game without one has none of
its code.

### Read the events

The fish of `examples/extras` has `AnimationEvents::default()` beside its player (the
first quote of [the part before](#mixing-and-cross-fading-animations)). Any system can
then read the messages; `examples/extras` counts them by name:

From `examples/extras/src/lib.rs`, lines 667-674:

```rust
    for event in events.read() {
        match scenes.event_name(event) {
            "Sway" => seen.sway += 1,
            "Beat" if now < ROLL_AT => seen.beat += 1,
            "Over" => seen.over += 1,
            _ => {}
        }
    }
```

- `events` is a parameter of the system, `mut events: MessageReader<AnimationEvent>`.
  A message is Bevy's way to pass a note from one system to others; each reader sees
  each message once.
- `scenes.event_name(event)` gives the name as text. A message itself holds numbers:
  `event.entity` (whose player), `event.scene`, `event.animation` (the animation's
  number) and `event.event` (the event's number among that animation's events, in the
  order of their times).
- A game would play a sound here instead of counting: where `"Sway"` is, a call to
  `audio.play` ([Sound](../audio.md)). No example does that from an event yet.

"Beat" and "Over" came from Blender with the file
([The `Event.<animation>.<name>` property](#the-eventanimationname-property)). "Sway" is
declared in code, for files you cannot change or events that depend on the game:

From `examples/extras/src/lib.rs`, lines 294-296:

```rust
    // An event declared in code, beside the ones that came from Blender.
    let idle = scenes.animation(fish, "Idle").unwrap();
    scenes.add_animation_event(fish, idle, 1.0, "Sway");
```

That is "Sway", one second into "Idle". It belongs to the loaded file, so every copy
spawned from it has it, and it is declared once, after loading.

### When an event is sent

- Each time the animation's time passes it: forwards or backwards, and every time round
  a repeating animation. Stopping exactly on an event sends it; starting from there
  does not send it again.
- One at time 0 is meant to be sent when the animation starts and each time it comes
  round. **In a repeating animation it is sent far too often as the engine stands**
  (167 times in four seconds in the run for this page): put the event a moment later,
  at 0.02 say, until that is mended.
- A long frame that plays through several events sends them all, in order.
- With an `AnimationBlend`, the events are those of whichever animation has **more than
  half** the weight: a walk fading into a run does not step twice. At exactly half, the
  player's own animation is the one heard.
- [Animation layers](layers.md#animation-layers) send no events.
- A message arrives at most a frame after the pose that passed its moment was shown.

### Settings and defaults

| | What it is |
|---|---|
| `AnimationEvents::default()` | The component: with it, the entity's player sends its events |
| `scenes.add_animation_event(scene, animation, time, name)` | Declares an event in code, `time` seconds into an animation; `false` if there is no such animation |
| `scenes.animation_events(scene, animation)` | That animation's events in the order of their times: (seconds, name) |
| `scenes.event_name(&event)` | The name of the event a message is about ("" once its scene is unloaded) |
| `event.entity`, `event.scene`, `event.animation`, `event.event` | Whose event, of which animation, and its number among that animation's events |

### Try changing

Each row is one change to `examples/extras/src/lib.rs` (19 checks pass as it stands).
The line that starts `fish:` prints the counts: `events 2 4 2` is two "Sway", four
"Beat" and two "Over".

| Change | What you see | What the checks report |
|---|---|---|
| No component: delete the line `AnimationEvents::default(),` | Nothing to see: the fish moves as before. The report line says `events 0 0 0` | 1 fails: "events from Blender and from code are sent once each time". "the events from Blender are in the file" still passes: the events are there, nobody sends them |
| An event past the end: `scenes.add_animation_event(fish, idle, 1.0, "Sway");` becomes `(fish, idle, 3.0, "Sway")` ("Idle" is 2 seconds long) | Nothing, and no warning: `add_animation_event` returns `true`. `events 0 4 2` | The same 1 fails |
| An event at the very start: `(fish, idle, 0.0, "Sway")` | Nothing to see, but the report line says `events 167 4 2`: "Sway" was sent on most frames of the four seconds "Idle" played, not three times. As the engine stands, an event at exactly 0 in a repeating animation is sent far too often; give it a small time such as 0.02 | The same 1 fails |
| Hold "Swim" at weight 1.0, not 0.5 (the first row of the table under [Mixing and cross-fading animations](#mixing-and-cross-fading-animations)) | During the hold the events are "Swim"'s, not "Idle"'s: `events 1 6 2` | The events check fails |
| A slow cross-fade, `FADE_SECONDS` 4.0 (the third row of the same table) | The first "Over" passes while "Roll" has under half the weight and is not sent: `events 2 4 1` | The events check fails |
| Play backwards: `player.speed = -1.0` | Events are sent as the time passes them going down too, and at each wrap from the start to the end | Not run: the unit test `events_are_sent_playing_backwards_too` in `crates/bevy_ps2/src/animation.rs` |

### Common mistakes

- **No message ever arrives.** The entity has no `AnimationEvents`, or the event's time
  is outside the animation (the build warns about one from Blender; one from code is
  taken without a word).
- **A sound on nearly every frame.** The event is at exactly 0 in a repeating animation
  (see above). Move it to 0.02.
- **Two footsteps where there should be one.** The event is at the start **and** at
  the animation's length: a repeating animation passes both each time round. Keep one.
- **The sound comes for every character at once.** Compare `event.entity` with the
  character you mean: every player with `AnimationEvents` sends its own.
- **Events stop while the upper body aims.** They do not; but the aim's own events are
  never sent, because it plays on a layer.

### Used in

Every example in which `AnimationEvents` or `AnimationEvent` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `AnimationEvents` at `examples/extras/src/lib.rs` line 301; `AnimationEvent` at line 440 | Counts the fish's "Beat" and "Over" from Blender and "Sway" from code, and checks that each came once each time |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `AnimationEvents` at `examples/hitboxes/src/lib.rs` line 174 | Two moments of the cut switch the hit area on and off |
| [`playground`](../blender/playground.md#the-playground-example) | `AnimationEvents` at `examples/playground/src/lib.rs` line 249 | Given to every figure as it arrives, so that its events are sent |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `AnimationEvents` at `examples/reactions/src/lib.rs` line 397; `AnimationEvent` at line 563 | A step sounds as the foot lands |

### What it costs

- Console status: **built for the console, not run on one yet**.
- Once a frame, for each player with `AnimationEvents`, the events of its animation are
  compared with the stretch of time the frame played. An animation without events is
  skipped, and a file without events carries nothing for them.

## The `Event.<animation>.<name>` property

### What it does

Names a moment in an animation that the game is told about: the frame a foot lands, the
frame a sword connects. It is how an [animation event](#animation-events) is written in
Blender.

### Where to put it in Blender

On any **object** of the collection; the armature is the natural place. Object tab →
Custom Properties → New. For one moment the value is a number; for several, set the
property's type to **Float Array**.

![The Custom Properties panel of an object named Body, with Event.Walk.Step holding the two numbers 0.250 and 0.750](../images/blender/properties-event.png)
*Two "Step" events in the animation "Walk", as a property of type Float Array.*

Why not pose markers, which is what Blender has for this: its glTF exporter does not
write them (tried with Blender 5.1).

### Value and default

| | |
|---|---|
| Name | `Event.`, the animation's name (its [NLA track's](../animation.md#animation-names-the-names-of-nla-tracks)), a dot, the event's name: `Event.Walk.Step` |
| Value | A number, or a list of numbers: seconds into the animation (the frame divided by the scene's frame rate) |
| Default | Not there: the animation has no events |

The animation's name may have dots in it (`Walk.001`): the event's name is what comes
after the last dot.

### What it becomes in the game

An event of that animation in the scene file. It is not kept in the object's
[`Properties`](../reference.md#properties), and it does not matter which object carried
it. An entity with `AnimationEvents` beside its player gets an `AnimationEvent` message
each time the animation plays through the moment.

### Example

In `examples/extras/assets/characters/CH_Lumen.glb`, on the armature `LumenRig`:

```text
Event.Swim.Beat = [0.25, 0.75]
Event.Roll.Over = 0.75
```

"Swim" is one second long, so the tail beats a quarter and three quarters of the way
through. The build's line for the file counts them:

```text
gltf2scene: .../characters/CH_Lumen.scn: 7 objects, 1 meshes, 200 triangles, ... 3 animations, 1 armatures, 3 animation events, 19133 bytes
```

### The same from code

`Scenes::add_animation_event`, with the animation's number where the property has its
name:

From `examples/extras/src/lib.rs`, lines 295-296:

```rust
    let idle = scenes.animation(fish, "Idle").unwrap();
    scenes.add_animation_event(fish, idle, 1.0, "Sway");
```

And a check of the same example reads back what came from Blender:

From `examples/extras/src/lib.rs`, lines 816-819:

```rust
        scenes.animation(loaded.fish, "Swim").is_some_and(|swim| {
            let events: Vec<(f32, &str)> = scenes.animation_events(loaded.fish, swim).collect();
            events == [(0.25, "Beat"), (0.75, "Beat")]
        }),
```

### What the converter and the loader do

1. Blender's exporter writes an object's custom properties into the glTF file as the
   object's "extras" (the exporter's **Custom Properties** box must be ticked).
2. At build time, in `tools/gltf2scene.py`: `object_events` collects every property of
   every object whose name starts with `Event.` and has two dots or more, and splits it
   at the last dot into the animation's and the event's name. `properties_of` leaves
   those out of the object's own properties. `convert` then hands each animation its
   events, and `events_of` writes one entry for every time: the animation's number, the
   seconds, the name. They go at the very end of the scene file, and only if there are
   any.
3. At load time `parse` in `crates/bevy_ps2/src/scene.rs` reads them and
   `Clip::add_event` keeps each animation's list in the order of the times.
4. While the game runs, the job `send_events` in `crates/bevy_ps2/src/animation.rs`
   writes the messages (`crossed` decides which events a frame passed).

Custom properties on an *action* are written by Blender only in the exporter's
"Actions" mode, not in the "NLA Tracks" mode this book uses. Where they are written (or
in a file from another tool with `extras` on an animation), each number or list of
numbers there is an event by the property's own name, with no `Event.` prefix.

### Try changing

Each row was tried by changing the property in a copy of `CH_Lumen.glb` and running
`tools/gltf2scene.py` on it. As it stands the file has 3 events and the build prints no
note.

| Change | What the build says | What happens in the game |
|---|---|---|
| Zero: `Event.Swim.Beat = 0` | Nothing; 2 events | "Beat" is sent when "Swim" starts, and then far too often while it repeats: see [When an event is sent](#when-an-event-is-sent). Use a small time, not 0 |
| Negative: `Event.Swim.Beat = -0.5` | `note: animation 'Swim': event 'Beat' at -0.5 s is outside the animation (0 to 1 s) and will never be sent` | Never sent (`crossed` in `crates/bevy_ps2/src/animation.rs` looks only between 0 and the length) |
| Past the end: `Event.Swim.Beat = [0.25, 2.0]` | The same note for `2 s`; still 3 events | The one at 0.25 s is sent; the one at 2 s never |
| Text instead of a number: `Event.Swim.Beat = "0.25"` | `note: animation 'Swim': event 'Beat' is not a time or a list of times, left out`; 1 event | No "Beat". The same for a ticked box (a Boolean) and for an empty list |
| Missing | Nothing; the line no longer says `animation events` | No events; `AnimationEvents` on the entity does no harm |
| An animation that is not there: `Event.Jump.Land = 0.5` | `note: events for an animation 'Jump', which is not in this file, left out` | Nothing. Wrong capitals do the same: `Event.swim.Splash` gives the note for `'swim'` |
| Only one dot: `Event.Splash = 0.5` | Nothing | Not an event: an ordinary property `Event.Splash` of the object, readable through [`Properties`](../reference.md#properties). As a list it is left out with `property 'Event.Splash' is neither a number nor text` |
| On another object of the collection: `Event.Swim.Splash = 0.1` on the mesh `Lumen` | Nothing; 4 events | Sent like the others: the object does not matter |
| The same name on two objects: `Event.Swim.Beat = [0.5]` on the bone `Fin` as well | Nothing; still 3 events | One of the two is used and the other dropped without a note (`object_events` keeps the last one it reads). Write an event's times in one place |

### Common mistakes

- **One number where several are wanted.** A property of type Float holds one moment.
  For several, set its type to **Float Array**.
- **Frames typed as seconds.** Frame 18 at 24 frames a second is 0.75; a value of 18 is
  past the end of most animations and draws the "outside the animation" note.
- **The action's name between the dots.** It must be the NLA track's name, the one the
  game asks for.
- **The exporter's Custom Properties box is off.** Then no property of any object
  arrives, events included, and nothing warns.

### Used in

Every example in which `"Event.` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `"Event.` in `examples/extras/assets/characters/CH_Lumen.glb` | `Event.Swim.Beat` and `Event.Roll.Over` on the armature `LumenRig`; the example counts the messages and checks that they are in the file |
| [`hitboxes`](../hits/hit-areas.md#the-hitboxes-example) | `"Event.` at `examples/hitboxes/make-assets.py` line 33 | `hit_on` and `hit_off` on the animation `Slash` |
| [`playground`](../blender/playground.md#the-playground-example) | `"Event.` at `examples/playground/make-assets.py` line 253 | `cut_on` and `cut_off` for the hit area, `swish` for the sound and the dust, on the machine's arm |
| [`reactions`](../hits/reactions.md#the-reactions-example) | `"Event.` at `examples/reactions/make-assets.py` line 30 | `StepL` and `StepR` on the animation `Walk` |

### Limits and messages

- Console status: built for the console, not run on one yet.
- The three notes of the table above are all there are; none of them stops the build.
- An object keeps at most 255 properties of its own; `Event.` properties do not count
  towards that.

## Things attached to bones

Every bone of a character is an entity that the animations move, and Bevy already has
the way to make one thing follow another: make it a child. A
[`BoneAttachment`](../reference.md#boneattachment) does that by the bone's Blender name:
a sword in a hand, a hat on a head, a lantern on a belt. Its work starts when the first
one appears; a game without one has none of its code.

### Attach by the bone's name

`examples/extras` lets a small box ride on the fish's last bone:

From `examples/extras/src/lib.rs`, lines 306-313:

```rust
    // A box that rides on the fin: a little way along the bone.
    let small = meshes.add(Mesh::cube(0.25));
    commands.spawn((
        unlit(small, Color(255, 140, 0)),
        BoneAttachment::new(puppet, "Fin"),
        Rider,
        Transform::from_xyz(0.0, 0.3, 0.0),
    ));
```

- `unlit(..)` is this example's helper for a `Mesh3d` that no light changes; any entity
  can be attached, with a mesh or without.
- `BoneAttachment::new(puppet, "Fin")`: `puppet` is the entity the character was
  spawned under (the one with the `AnimationPlayer`), `"Fin"` the bone's name in
  Blender.
- The `Transform` is the place **relative to the bone**. A bone's own y axis runs along
  it, from its head (where it starts) to its tail: `(0.0, 0.3, 0.0)` is 30 cm along the
  fin.
- `Rider` is a marker of the example, to find the box in its checks.

In the first frame in which the bone exists, the entity becomes a child of the bone's
entity (it gets a `ChildOf`), and from then on it is an ordinary child: it is carried
along when the engine passes transforms down, after the animations have placed the
bones.

More to know:

- It can be spawned before the character: it waits, and attaches when the scene has
  been spawned under `root`.
- It works for any named object of a scene, not only bones.
- To let go, remove the `ChildOf` and the `BoneAttachment`. To move the thing to the
  other hand, insert a new `BoneAttachment`.
- `.in_metres()` keeps the `Transform` in metres when the armature is scaled in Blender
  (some exports scale an armature to a hundredth). Without it, what hangs on a scaled
  armature is scaled too. It is worked out once, when the thing attaches.
- The thing's place in the world is in its `GlobalTransform` after `PostUpdate`, like
  any child's.

### Settings and defaults

| Member | Default | What it is |
|---|---|---|
| `BoneAttachment::new(root, bone)` | | `root`: the entity the scene was spawned on or under; `bone`: the name in Blender |
| `in_metres` (`.in_metres()`) | `false` | Read the `Transform` in metres whatever the bone's scale |
| `bone_entity()` | `None` until attached | The bone's entity |
| `Transform` | at the bone's head | Relative to the bone; added if you give none |

### Try changing

Each row is one change to `examples/extras/src/lib.rs` (19 checks pass as it stands).

| Change | What you see | What the checks report |
|---|---|---|
| A name no bone has: `BoneAttachment::new(puppet, "Fin"),` becomes `BoneAttachment::new(puppet, "Fine"),` | The line `BoneAttachment: no object called "Fine"` once, and the box stays 30 cm above the middle of the world, where its own `Transform` puts it without a parent | 1 fails: "the box follows the fin" |
| Another bone: `"Head"` | The box sits 30 cm along the head bone and moves with the head, which hardly moves: 2 mm up and down where the fin swings 35 cm | 1 fails: "the box follows the fin", which wants it to rise and fall by more than 5 cm. It is attached, and exactly where the bone puts it |
| At the bone's start: `Transform::from_xyz(0.0, 0.3, 0.0),` becomes `Transform::from_xyz(0.0, 0.0, 0.0),` | The box sits on the joint where the fin begins, not 30 cm along it (the `Transform` is relative to the bone) | Read from `attach` in `crates/bevy_ps2/src/attach.rs`, not run |
| In metres: `BoneAttachment::new(puppet, "Fin").in_metres(),` | Nothing changes: the armature of `CH_Lumen.glb` is not scaled. On an armature scaled to a hundredth the box would keep its size and its 30 cm, where without it both shrink a hundredfold | Not run; the two unit tests at the end of `crates/bevy_ps2/src/attach.rs` hold both cases |
| Hide the fish: after the line `Puppet,` add `bevy_ps2::Hidden,` | The fish is gone and the box with it: it is a child of the fin's bone | "the scene is in the picture" fails; "the box follows the fin" still passes (from the run noted under [the `extras` example](../models/billboards-and-copies.md#the-extras-example)) |

### Common mistakes

- **The thing stays at the middle of the world.** The name is wrong: look for the line
  `BoneAttachment: no object called "..."` in the output. It is printed once.
- **The thing is huge or tiny.** The armature is scaled in Blender: add `.in_metres()`,
  or apply the scale in Blender (**Ctrl+A → Scale**).
- **It points the wrong way.** A bone's y axis runs along the bone. Turn the thing in
  its own `Transform`.
- **`root` is a bone or the mesh.** It must be the entity with the `AnimationPlayer`.
  With any other entity the attachment waits for ever, without a message.
- **Hiding the character hides the thing.** It is a child of the bone, so it is hidden,
  moved and despawned with the character.

### Used in

Every example in which `BoneAttachment` is found (looked for by `tools/doc-page.py index`
in every example's code, asset scripts and asset files; the words looked for are the ones
in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../models/billboards-and-copies.md#the-extras-example) | `BoneAttachment` at `examples/extras/src/lib.rs` line 310 | A box rides 30 cm along the fish's `Fin` bone; a check compares its place with the bone's every frame |

### What it costs

- Console status: **built for the console, not run on one yet**. It passes its checks on
  a PC and in a browser.
- Nothing per frame beyond being a child: once attached, the job only skips it.
