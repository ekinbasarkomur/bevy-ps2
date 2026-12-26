# `Event.<animation>.<name>`

Category: [Properties](README.md) › Animation

## What it does

Names a moment in an animation that the game is told about: the frame a foot lands,
for the footstep sound; the frame a sword connects. The game hears of it each time the
animation plays through that moment.

## Where to put it in Blender

On any **object** of the collection that has the animation; the armature is the natural
place. Object tab → Custom Properties → New. For several moments, set the property's
type to **Float Array**.

![The Custom Properties panel of an object named Body, with Event.Walk.Step holding the two numbers 0.250 and 0.750](../images/blender/properties-event.png)

## Value and default

| | |
|---|---|
| Name | `Event.`, the animation's name (its [NLA track's](animation-names.md)), a dot, the event's name: `Event.Walk.Step` |
| Value | A number, or a list of numbers: seconds into the animation (the frame divided by the scene's frame rate) |
| Default | Not there: the animation has no events |

## What it becomes in the game

An event of that animation in the scene file. It is not kept in the object's
`Properties`. An entity with [`AnimationEvents`](../reference.md#animationevents)
beside its animation player gets an [`AnimationEvent`](../reference.md#animationevent)
message each time. See [Animation events](../features/animation-events.md).

## Example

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

## Shown by

- [`extras`](../examples/extras.md): the armature `LumenRig` of `CH_Lumen` has
  `Event.Swim.Beat` = `[0.25, 0.75]` and `Event.Roll.Over` = `0.75`; the example reads the
  messages and checks that they arrive.

## Used in

Every example in which `"Event.` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`extras`](../examples/extras.md) | `"Event.` in `examples/extras/assets/characters/CH_Lumen.glb` |  |

## Limits and messages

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
- The guides: [Animation events in Blender](../BLENDER.md#animation-events) and
  [in the game](../models.md#4-animation-events).
