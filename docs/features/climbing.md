# Climbing

Category: [Features](README.md) › Collision and movement

## What it is

Once a character hangs from a ledge, a `Climb` moves it: along the ledge hand over
hand, up to a ledge above, over the top onto the floor, or off it. The hands hold a
point of the ledge and the body is pulled after them by a critically damped spring, so
it follows smoothly and never swings past.

## Turn it on

Start a [`Climb`](../reference.md#climb) from the `Grab` that `vault_check` found, keep
it in a component of the game's own, and call `update` once a frame. It is plain data
and a method, no system: a game without a `Climb` has none of its code.

## Smallest example

```rust
// ✕ pressed while walking, with a ledge to grab in front:
if let Some(LedgeMove::Grab(grab)) = vault_check(collision, &ledges, feet, facing, &rules.body)
    && let Some(climb) = Climb::start(&grab, collision, &ledges, feet, &rules)
{
    player.climb = Some(climb);
}

// Every frame while climbing (input is a ClimbInput: side, up, jump, let_go):
match climb.update(collision, &ledges, input, &rules, STEP) {
    ClimbState::ClimbedUp => { /* walking again, standing at climb.feet() */ }
    ClimbState::Dropped => { /* falling from climb.feet(), at climb.velocity() */ }
    _ => {} // Hanging, Shuffling, ReachingUp, PullingUp: pick the animation by it
}
transform.translation = climb.feet();
```

## Settings and defaults

[`ClimbRules`](../reference.md#climbrules):

| Setting | Default | What it is |
|---|---|---|
| `body` | `Climber::default()` | Size and reach |
| `shuffle_speed` | 0.9 | Metres a second along a ledge |
| `reach_up` | 1.1 | The highest a ledge above may be over the hands |
| `reach_side` | 0.6 | How far to the side it may be |
| `reach_in` | 0.6 | How far set back into the wall it may be |
| `join` | 0.3 | Ledge pieces whose ends are closer are one ledge |
| `grip` | 0.2 | Half the width between the hands |
| `hang`, `hands`, `pull` | settling in 0.45, 0.15, 0.35 s | The springs: body hanging, hands to a new hold, body over the top |

## Blender properties

None: this is set in code.

## Example program

- [`climb`](../examples/climb.md): a figure grabs a shelf, lets go, grabs it again,
  moves along it, reaches up to the top of the wall and pulls itself up.

## Used in

Every example in which `Climb`, `ClimbInput`, `ClimbRules`, `ClimbState` or `Spring` is
found (looked for by `tools/doc-page.py index` in every example's code, asset scripts and
asset files; the words looked for are the ones in this sentence):

| Example | Where | What it does there |
|---|---|---|
| [`climb`](../examples/climb.md) | `Climb` at `examples/climb/src/lib.rs` line 114; `ClimbInput` at line 279; `ClimbRules` at line 103; `ClimbState` at line 296 |  |

## Cost and limits

- Console status: **built for the console, not run on one yet**. On a PC the example
  measured at most 8 µs a frame in a release build.
- No allocation. A frame of hanging still is two spring steps and one capsule sweep.
- Not yet: climbing down from a floor onto a ledge below; round corners; jumping from
  ledge to ledge across a gap; freeing one arm to act.
- The body hangs straight down from the hold: it does not swing.
- The engine has no climbing animation: pick one by `ClimbState`, and hold the hands
  to the ledge with `HandIk`.

## Guide and reference

- Guide: [Collision: 2e. Climbing: the body on a spring](../collision.md#2e-climbing-the-body-on-a-spring)
- Reference: [`Climb`](../reference.md#climb), [`ClimbInput`](../reference.md#climbinput),
  [`ClimbRules`](../reference.md#climbrules), [`ClimbState`](../reference.md#climbstate),
  [`Spring`](../reference.md#spring)
- Related features: [Grab points and vaulting](grab-points.md),
  [Hands on points](hand-ik.md), [Sweeps: things that move](sweeps.md)
