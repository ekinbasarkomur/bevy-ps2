# `AimTarget`

Category: [Properties](README.md) › Aim and gameplay

## What it does

Marks the object as something that may be aimed at. A camera with aim assist is helped
onto it: the view is pulled a little towards it and the stick slows down near it. No
list of targets is kept anywhere in the game's code.

## Where to put it in Blender

On any **object** of a level, prop or character collection: Object tab → Custom
Properties → New. Put it on the object whose origin moves with the thing: an enemy's
root.

## Value and default

| | |
|---|---|
| Value | A number is the target's priority; an on/off switch that is on arrives as 1; text counts as 0 |
| Default | Not there: the object is never helped onto |

## What it becomes in the game

The component [`AimTarget { priority, offset }`](../reference.md#aimtarget), **once the
game has registered it**: `app.property::<AimTarget>("AimTarget")`. `priority` is the
value; `offset` comes from [`AimHeight`](AimHeight.md) beside it. See
[Aim assist by property](../features/aim-targets.md),
[Aim assist](../features/aim-assist.md) and
[Properties that become components](../features/properties-as-components.md).

## Example

In Blender, on the object `Boss`:

```text
AimTarget = 3
AimHeight = 1.6
```

In Rust:

```rust
app.property::<AimTarget>("AimTarget");

commands.spawn((Camera3d::default(), Transform::default(), Look::default(),
                AimAssist { level: Some(level), ..default() }));
```

## Shown by

- [`aim-targets`](../examples/aim-targets.md): five objects of its level `LVL_Range`
  have `AimTarget` (on for `Left`, `TwinA`, `TwinB` and `Grunt`; 3 for `Boss`) and
  `Decoy` has none. Its checks: only those five are targets, the value is the
  component's priority, and `Boss` wins over `Grunt` nearer the middle. The level is
  written by a script as Blender would export it.

## Used in

Every example in which `"AimTarget"` is found (looked for by `tools/doc-page.py index` in
every example's code, asset scripts and asset files; the words looked for are the ones in
this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim-targets`](../examples/aim-targets.md) | `"AimTarget"` at `examples/aim-targets/make-assets.py` line 31 |  |

## Limits and messages

- Console status: built for the console, not run on one yet.
- Without the registration nothing happens: unlike `SpawnPoint` or `Rotate`, the engine
  does not read this property by itself.
- A higher priority wins: with the camera's `priority` setting at 1, a target of
  priority 1 beats one of priority 0 anywhere in the cone. Give crates −1.
- The entity needs a `GlobalTransform`, which every object of a spawned scene has.
- Taking the component off an entity (it died, it became a friend) stops its help.
- The converter prints nothing for it.
- The guide: [Aim assist by property](../collision.md#aim-assist-by-property).
