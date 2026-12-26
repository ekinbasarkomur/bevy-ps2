# Animation events

Category: [Features](README.md) › Animation

## What it is

An event is a named moment in an animation that the game is told about: the frame a
foot lands, for the footstep sound. Events are written in Blender as a custom property,
or declared in code, and arrive in the game as `AnimationEvent` messages.

## Turn it on

Put [`AnimationEvents`](../reference.md#animationevents) on the entity with the
`AnimationPlayer` and read the messages. The work is a job enlisted when the first
`AnimationEvents` appears: it costs nothing unless used.

## Smallest example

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

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AnimationEvents::default()` | | The component: with it, the entity's animation sends its events |
| `scenes.add_animation_event(scene, animation, time, name)` | | Declares an event in code, `time` seconds into an animation; `false` if there is no such animation |
| `scenes.animation_events(scene, animation)` | | That animation's events in the order of their times: (seconds, name) |
| `scenes.event_name(&event)` | | The name of the event a message is about |
| `event.entity`, `event.scene`, `event.animation`, `event.event` | | Whose event, of which animation, and its number among that animation's events |

## Blender properties

- [`Event.<animation>.<name>`](../properties/Event.md): the time in seconds, or a list
  of times, on any object of the collection (the armature is the natural place).

## Example program

- [`extras`](../examples/extras.md): a fish with `Event.Swim.Beat` and `Event.Roll.Over`
  on its armature; the beats of its tail are counted.

## Used in

Every example in which `AnimationEvents` or `AnimationEvent` is found (looked for by
`tools/doc-page.py index` in every example's code, asset scripts and asset files; the
words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `AnimationEvents` at `examples/extras/src/lib.rs` line 301; `AnimationEvent` at line 440 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- An event is sent each time the animation's time passes it, backwards too, and every
  time round a repeating animation. One at time 0 is sent when the animation starts.
- Messages arrive at most a frame after the pose that passed them was shown.
- With an `AnimationBlend`, the events are those of whichever animation has more than
  half the weight. Animation layers send no events.
- Blender's pose markers are not used: its glTF exporter does not write them.

## Guide and reference

- Guide: [More for models: 4. Animation events](../models.md#4-animation-events),
  [From Blender to the PS2: Animation events](../BLENDER.md#animation-events)
- Reference: [`AnimationEvents`](../reference.md#animationevents),
  [`AnimationEvent`](../reference.md#animationevent), [`Scenes`](../reference.md#scenes)
- Related features: [Animations from Blender](animations.md),
  [Mixing and cross-fading animations](animation-blends.md)
