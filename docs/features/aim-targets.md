# Aim assist by property

Category: [Features](README.md) › Hits and aiming

## What it is

Aim assist with no list of targets anywhere. Put `AimTarget` on what may be aimed at
(in Blender, as a custom property), `AimAssist` on the camera, and read the help off
the camera's `AimHelp`. Targets can have a priority (a boss before its guards), and
the target that has the help keeps it until another is clearly nearer.

## Turn it on

Add [`AimAssist`](../reference.md#aimassist) to the camera, or to any entity that
aims, and [`AimTarget`](../reference.md#aimtarget) to the targets. The job is enlisted
by the first `AimAssist`: a game without one has none of this code.

## Smallest example

```rust
// In Blender: the custom property AimTarget on each enemy, AimHeight = 1.2. Once:
app.property::<AimTarget>("AimTarget");

commands.spawn((Camera3d::default(), Transform::default(), Look::default(),
                AimAssist { level: Some(level), ..default() }));

fn look(mut cameras: Query<(&AimHelp, &mut Look)>) {
    for (help, mut look) in &mut cameras {
        look.yaw += help.turn.x;
        look.pitch += help.turn.y;
        look.stick_speed = TURN_SPEED * help.slow;
    }
}
```

## Settings and defaults

| Setting | Default | What it is |
|---|---|---|
| `AimTarget::priority` | 0 | Added to the target's score, times the camera's `priority` |
| `AimTarget::offset` | zero | Where on it to aim, in its own space (a figure's chest) |
| `AimAssist::assist` | `Assist::default()` | Cone, pull, slow-down, reach, preference |
| `AimAssist::from` | `AimFrom::Transform` | Where it looks from; `AimFrom::Angles { eye, yaw, pitch }` for a camera that eases |
| `AimAssist::priority` | 1.0 | What one step of a target's priority adds to its score |
| `AimAssist::stick` | 0.25 | The lead the target that helped last frame keeps; 0 switches it off |
| `AimAssist::level` | `None` | A level whose walls hide targets |
| `AimHelp` | `AimHelp::NONE` | This frame's help: `turn`, `slow`, `target` (the entity) |

## Blender properties

- [`AimTarget`](../properties/AimTarget.md): the object may be aimed at; a number is
  its priority.
- [`AimHeight`](../properties/AimHeight.md): lifts the aim point above the object's
  origin.

The game registers the property once: `app.property::<AimTarget>("AimTarget")`.

## Example program

- [`aim-targets`](../examples/aim-targets.md): a range whose objects with `AimTarget`
  are targets and one without is never helped; priority and stickiness checked.

## Used in

Every example in which `AimTarget`, `AimAssist`, `AimFrom`, `AimHelp` or `Assist` is found
(looked for by `tools/doc-page.py index` in every example's code, asset scripts and asset
files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`aim`](../examples/aim.md) | `Assist` at `examples/aim/src/lib.rs` line 76 |  |
| [`aim-targets`](../examples/aim-targets.md) | `AimTarget` at `examples/aim-targets/src/lib.rs` line 145; `AimAssist` at line 190; `AimFrom` at line 201; `AimHelp` at line 143; `Assist` at line 55 |  |
| [`targets`](../examples/targets.md) | `Assist` at `examples/targets/src/lib.rs` line 103 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**.
- The help is written after `Update`; the game reads it in the next `Update`.
- Every `AimAssist` looks at every entity with an `AimTarget` and a `GlobalTransform`,
  every frame.
- Taking `AimTarget` off an entity stops its help at once; taking `AimAssist` off a
  camera sets its `AimHelp` back to `AimHelp::NONE`.

## Guide and reference

- Guide: [Collision: Aim assist by property](../collision.md#aim-assist-by-property)
- Reference: [`AimTarget`](../reference.md#aimtarget), [`AimAssist`](../reference.md#aimassist),
  [`AimFrom`](../reference.md#aimfrom), [`AimHelp`](../reference.md#aimhelp),
  [`Assist`](../reference.md#assist)
- Related features: [Aim assist](aim-assist.md),
  [Properties that become components](properties-as-components.md),
  [Hit queries: shots and swings](hit-queries.md)
